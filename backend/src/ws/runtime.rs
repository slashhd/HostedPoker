//! Owned production room tasks and prepared solver attachment.

pub(super) mod durable;
#[cfg(test)]
mod durable_tests;
#[cfg(test)]
mod failure_tests;
mod ownership;
#[cfg(test)]
mod result_hold_tests;
mod settings;
#[cfg(test)]
mod settings_deferred_close_race;
mod settings_jobs;
#[cfg(test)]
mod settings_jobs_tests;
pub(crate) mod settings_lookup;
#[cfg(test)]
pub(super) mod settings_test_probe;
#[cfg(test)]
mod settings_tests;
#[cfg(test)]
mod settings_wire_fixture;
#[cfg(test)]
mod settings_wire_lifetime;
#[cfg(test)]
mod settings_wire_races;
#[cfg(test)]
mod settings_wire_tests;
mod settings_work;
mod shutdown;

use super::{
    Admission,
    actor::RoomActor,
    admission::{AdmissionContext, AdmissionError, CreateRoom, JoinRoom},
    clock::TokioClock,
    commands::ActorError,
    mailbox::ActorHandle,
    nlhe::NlheGame,
    nlhe_transport::NlheTransport,
    registry::RoomRegistry,
    settlement_port::SettlementRequest,
};
use ownership::{Entry, Retirement, State};
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::Semaphore;

/// Creation or owned-task failure, without introducing another authentication authority.
#[derive(Debug, thiserror::Error)]
pub enum RuntimeError {
    /// The shared admission service rejected the request.
    #[error(transparent)]
    Admission(#[from] AdmissionError),
    /// Engine attachment or execution failed.
    #[error(transparent)]
    Actor(#[from] ActorError),
    /// An owned task panicked.
    #[error("room task failed")]
    Task(#[from] tokio::task::JoinError),
    /// The lifetime owner is stopped or unavailable.
    #[error("room runtime unavailable")]
    Stopped,
    /// All 128 ownership slots are occupied, including pending settlements.
    #[error("room runtime capacity exhausted")]
    Full,
    /// Completed hands remain without an exact definite durable receipt.
    #[error("{} completed hands remain unresolved", .0.len())]
    Unresolved(Vec<Arc<crate::db::hands::FrozenHand>>),
    /// Completed outcomes could not be frozen; includes any other unresolved frozen hands.
    #[error("{} completed outcomes could not be frozen; {} frozen hands remain unresolved", outcomes.len(), frozen.len())]
    UnresolvedUnfrozen {
        /// Exact room and outcome identities whose freezing failed.
        outcomes: Vec<UnfrozenCompletion>,
        /// Frozen completions also awaiting definite receipts.
        frozen: Vec<Arc<crate::db::hands::FrozenHand>>,
    },
    /// Preparation was interrupted before an exact outcome existed.
    #[error("{} hands remain in settlement preparation", hands.len())]
    UnresolvedPlanning {
        /// Terminal hands whose engine-owned preparation did not finish.
        hands: Vec<PlanningHand>,
        /// Other completed outcomes awaiting freezing.
        outcomes: Vec<UnfrozenCompletion>,
        /// Other frozen completions awaiting definite receipts.
        frozen: Vec<Arc<crate::db::hands::FrozenHand>>,
    },
    /// The fixed graceful drain window elapsed; durability is not confirmed.
    #[error("room settlement drain exceeded 30 seconds; durability is unconfirmed")]
    DrainTimeout,
}

/// Identity retained when a completed outcome cannot yet be frozen for persistence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnfrozenCompletion {
    /// Room identity, including its incarnation.
    pub room: super::RoomIdentity,
    /// Completed hand and settlement revision.
    pub outcome: crate::engine::outcome::OutcomeIdentity,
}

/// Identity retained before a settlement payload and its hash exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanningHand {
    /// Exact room incarnation owning the work.
    pub room: super::RoomIdentity,
    /// Terminal hand retained by the engine's planner.
    pub hand: crate::engine::ids::HandId,
}

/// Successful admission plus the live typed actor command destination.
#[derive(Debug)]
pub struct CreatedRoom {
    /// Creator/admin membership from the shared registry.
    pub admission: Admission,
    /// Commands remain subject to the actor's session and membership checks.
    pub actor: ActorHandle<NlheGame>,
}

/// Cloneable service handle; does not extend the startup owner's lifetime.
#[derive(Debug, Clone)]
pub struct RoomService {
    registry: RoomRegistry,
    state: Weak<Mutex<State>>,
    slots: Arc<Semaphore>,
}

/// Startup owner for at most 128 actors and their bounded settlement mailboxes.
/// Retain beside `AuthRuntime`; shut rooms down before revoking auth or closing the DB.
#[derive(Debug)]
pub struct RoomRuntime {
    state: Arc<Mutex<State>>,
    slots: Arc<Semaphore>,
    durable_worker: Option<durable::Worker>,
}

impl RoomRuntime {
    #[cfg(test)]
    fn with_settings_probe(
        registry: RoomRegistry,
        probe: Arc<settings_test_probe::Probe>,
    ) -> Result<(RoomService, Self), RuntimeError> {
        let (service, owner) = Self::start(registry);
        owner.lock()?.probe = Some(probe);
        Ok((service, owner))
    }

    /// Uses the application's existing registry, database and authentication fence.
    #[must_use]
    pub fn start(registry: RoomRegistry) -> (RoomService, Self) {
        Self::start_owned(registry, State::default(), None)
    }

    fn start_owned(
        registry: RoomRegistry,
        state: State,
        durable_worker: Option<durable::Worker>,
    ) -> (RoomService, Self) {
        let state = Arc::new(Mutex::new(state));
        let slots = Arc::new(Semaphore::new(durable::CAPACITY));
        (
            RoomService {
                registry,
                state: Arc::downgrade(&state),
                slots: Arc::clone(&slots),
            },
            Self {
                state,
                slots,
                durable_worker,
            },
        )
    }

    /// Transfers one request to trusted persistence without acknowledging it.
    /// # Errors
    /// Refuses poisoned ownership state.
    pub fn try_settlement(&mut self) -> Result<Option<SettlementRequest>, RuntimeError> {
        for entry in &mut self.lock()?.entries {
            match entry.settlements.try_recv() {
                Ok(request) => return Ok(Some(request)),
                Err(
                    tokio::sync::mpsc::error::TryRecvError::Empty
                    | tokio::sync::mpsc::error::TryRecvError::Disconnected,
                ) => {}
            }
        }
        Ok(None)
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, State>, RuntimeError> {
        self.state.lock().map_err(|_| RuntimeError::Stopped)
    }
}

impl RoomService {
    pub(super) fn transport_registry(&self) -> RoomRegistry {
        self.registry.clone()
    }

    /// Prepares custom tables off-runtime, then publishes and attaches without another await.
    /// # Errors
    /// Refuses stopped/full ownership, invalid admission, solver saturation and engine errors.
    /// # Cancel Safety
    /// All awaits precede publication; failed attachment retires the provisional room.
    pub async fn create(
        &self,
        context: AdmissionContext,
        request: CreateRoom,
    ) -> Result<CreatedRoom, RuntimeError> {
        let state = self.state.upgrade().ok_or(RuntimeError::Stopped)?;
        {
            let mut state = state.lock().map_err(|_| RuntimeError::Stopped)?;
            state.reap()?;
        }
        let permit = Arc::clone(&self.slots).try_acquire_owned().map_err(|_| {
            if self.slots.is_closed() {
                RuntimeError::Stopped
            } else {
                RuntimeError::Full
            }
        })?;
        let (admission, solver) = self.registry.create_prepared(context, request).await?;
        let retirement = Retirement::new(self.registry.clone(), &admission.handle);
        let (mut actor, handle, settlements) = RoomActor::attach(
            &admission.handle,
            move |settings, grants| NlheGame::new(settings, grants, solver),
            Arc::new(TokioClock),
        )?;
        let mut state = state.lock().map_err(|_| RuntimeError::Stopped)?;
        if self.slots.is_closed() {
            return Err(RuntimeError::Stopped);
        }
        if state.tasks.len() >= 128 {
            return Err(RuntimeError::Full);
        }
        if let Some(durable) = &state.durable {
            actor.completion_ledger = Some(Arc::clone(&durable.ledger));
            actor.enable_durable_settlements(
                durable
                    .sender
                    .as_ref()
                    .ok_or(RuntimeError::Stopped)?
                    .clone(),
                Arc::clone(&durable.clock),
            );
        }
        actor.enable_transport::<NlheTransport>(&handle)?;
        let task_retirement = Retirement::new(self.registry.clone(), &admission.handle);
        #[cfg(test)]
        {
            actor.settings_probe = state.probe.clone();
        }
        let abort = state.tasks.spawn(async move {
            let _retirement = task_retirement;
            actor.run().await
        });
        state.entries.push(Entry {
            actor: handle.clone(),
            settings_slot: Arc::new(Semaphore::new(1)),
            retirement,
            abort,
            settlements,
            _permit: permit,
        });
        drop(state);
        Ok(CreatedRoom {
            admission,
            actor: handle,
        })
    }

    /// Delegates ID/code/password admission to the same registry and live actor.
    /// # Errors
    /// Refuses stopped ownership or any shared admission policy violation.
    pub async fn join(
        &self,
        context: AdmissionContext,
        request: JoinRoom,
    ) -> Result<Admission, RuntimeError> {
        if self.slots.is_closed() || self.state.upgrade().is_none() {
            return Err(RuntimeError::Stopped);
        }
        Ok(self.registry.join(context, request).await?)
    }
}
