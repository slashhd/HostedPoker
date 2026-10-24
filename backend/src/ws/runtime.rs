//! Owned production room tasks and prepared solver attachment.

#[cfg(test)]
mod failure_tests;
mod ownership;
mod settings;
#[cfg(test)]
mod settings_tests;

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
}

impl RoomRuntime {
    /// Uses the application's existing registry, database and authentication fence.
    #[must_use]
    pub fn start(registry: RoomRegistry) -> (RoomService, Self) {
        let state = Arc::new(Mutex::new(State::default()));
        let slots = Arc::new(Semaphore::new(128));
        (
            RoomService {
                registry,
                state: Arc::downgrade(&state),
                slots: Arc::clone(&slots),
            },
            Self { state, slots },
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

    /// Stops owned actors and returns unacknowledged immutable settlement work.
    /// This is not durable draining: task22 must persist work before acknowledging it.
    /// # Errors
    /// Reports actor failures, task panics or poisoned ownership state after stopping tasks.
    /// # Cancel Safety
    /// Cancellation leaves tasks aborted and all receivers retained by this owner.
    pub async fn shutdown(&mut self) -> Result<Vec<SettlementRequest>, RuntimeError> {
        self.slots.close();
        self.lock()?.tasks.abort_all();
        let mut failure = None;
        while let Some(result) = std::future::poll_fn(|context| {
            self.state.lock().map_or_else(
                |_| std::task::Poll::Ready(None),
                |mut state| state.tasks.poll_join_next(context),
            )
        })
        .await
        {
            match result {
                Ok(Ok(())) => {}
                Ok(Err(error)) => failure = Some(RuntimeError::Actor(error)),
                Err(error) if error.is_cancelled() => {}
                Err(error) => failure = Some(RuntimeError::Task(error)),
            }
        }
        let mut state = self.lock()?;
        if let Some(error) = failure {
            return Err(error);
        }
        let mut pending = Vec::new();
        for entry in &mut state.entries {
            while let Ok(request) = entry.settlements.try_recv() {
                pending.push(request);
            }
        }
        state.entries.clear();
        Ok(pending)
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, State>, RuntimeError> {
        self.state.lock().map_err(|_| RuntimeError::Stopped)
    }
}

impl Drop for RoomRuntime {
    fn drop(&mut self) {
        self.slots.close();
        let mut state = match self.state.lock() {
            Ok(state) => state,
            Err(poisoned) => poisoned.into_inner(),
        };
        state.tasks.abort_all();
        state.entries.clear();
        drop(state);
    }
}

impl RoomService {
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
        actor.enable_transport::<NlheTransport>(&handle)?;
        let mut state = state.lock().map_err(|_| RuntimeError::Stopped)?;
        if self.slots.is_closed() {
            return Err(RuntimeError::Stopped);
        }
        if state.tasks.len() >= 128 {
            return Err(RuntimeError::Full);
        }
        let task_retirement = Retirement::new(self.registry.clone(), &admission.handle);
        let abort = state.tasks.spawn(async move {
            let _retirement = task_retirement;
            actor.run().await
        });
        state.entries.push(Entry {
            _retirement: retirement,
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
