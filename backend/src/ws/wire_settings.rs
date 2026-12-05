use super::{
    PreparedSettings, RoomHandle, delivery::Delivery, game::RoomGame, ingress::IngressGate,
};
use crate::{
    auth::SessionLease,
    engine::money::Revision,
    protocol::{
        dto::{counts::V1, scalars::CommandId},
        events::{CommandStatus, ServerMessage},
    },
};
use std::sync::{
    Arc, Condvar, Mutex, Weak,
    atomic::{AtomicBool, Ordering},
};
use tokio::sync::{OwnedSemaphorePermit, Semaphore, oneshot};

pub(super) struct SettingsReply {
    pub session: SessionLease,
    pub membership: Option<Arc<IngressGate>>,
    command: CommandId,
    pub delivery: Weak<Delivery>,
    armed: bool,
}

impl SettingsReply {
    pub fn new(command: CommandId, member: &RoomHandle, delivery: &Arc<Delivery>) -> Self {
        Self {
            session: member.session.clone(),
            membership: delivery.membership(member.identity()),
            command,
            delivery: Arc::downgrade(delivery),
            armed: true,
        }
    }

    pub const fn disarm(&mut self) {
        self.armed = false;
    }

    pub fn finish(mut self, revision: Revision, status: CommandStatus) {
        self.resolve(revision, status);
    }

    pub const fn is_pending(&self) -> bool {
        self.armed
    }

    pub fn resolve(&mut self, revision: Revision, status: CommandStatus) {
        if !self.armed {
            return;
        }
        self.disarm();
        if let Some(gate) = &self.membership
            && let Some(delivery) = self.delivery.upgrade()
        {
            delivery.settings_result(
                gate.identity,
                &ServerMessage::CommandResult {
                    protocol_version: V1,
                    command_id: self.command,
                    revision: revision.into(),
                    status,
                },
            );
        }
    }
}

impl Drop for SettingsReply {
    fn drop(&mut self) {
        if self.armed
            && let Some(gate) = &self.membership
            && let Some(delivery) = self.delivery.upgrade()
        {
            delivery.close_settings_binding(gate.identity);
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub(super) enum SettingsPreparationError {
    #[error("invalid room password")]
    InvalidPassword,
    #[error("invalid settings")]
    InvalidSettings,
    #[error("settings worker busy")]
    Busy,
    #[error("settings preparation failed")]
    Internal,
}

pub(super) type PreparedSettingsResult<Engine> =
    Result<PreparedSettings<Engine>, SettingsPreparationError>;

#[derive(Clone, Copy, Debug)]
enum Start {
    Proceed,
    Cancel,
}

#[derive(Debug)]
struct StartGate {
    slot: Mutex<Option<Start>>,
    wake: Condvar,
    cancelled: AtomicBool,
}

#[derive(Debug, Clone)]
pub(super) struct WorkerControl(Arc<StartGate>);

impl WorkerControl {
    pub fn cancel(&self) {
        self.0.cancelled.store(true, Ordering::Release);
        self.signal(Start::Cancel);
    }

    fn signal(&self, message: Start) {
        let mut slot = self
            .0
            .slot
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if slot.is_none() {
            *slot = Some(message);
        }
        drop(slot);
        self.0.wake.notify_one();
    }
}

impl Drop for WorkerControl {
    fn drop(&mut self) {
        self.cancel();
    }
}

pub(super) struct WorkerGate(Arc<StartGate>);

impl WorkerGate {
    pub fn wait(self) -> bool {
        let mut slot = self
            .0
            .slot
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        while slot.is_none() {
            slot = self
                .0
                .wake
                .wait(slot)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        let message = slot.take();
        drop(slot);
        match message {
            Some(Start::Proceed) => !self.0.cancelled.load(Ordering::Acquire),
            Some(Start::Cancel) | None => false,
        }
    }
}

pub(super) enum PreparationControl {
    Immediate,
    Worker(WorkerControl),
}

impl PreparationControl {
    pub fn worker() -> (Self, WorkerControl, WorkerGate) {
        let gate = Arc::new(StartGate {
            slot: Mutex::new(None),
            wake: Condvar::new(),
            cancelled: AtomicBool::new(false),
        });
        let control = WorkerControl(Arc::clone(&gate));
        (Self::Worker(control.clone()), control, WorkerGate(gate))
    }

    pub fn proceed(&self) {
        match self {
            Self::Immediate => {}
            Self::Worker(control) => control.signal(Start::Proceed),
        }
    }
}

#[derive(Debug)]
pub(super) struct WireSettingsJobLease {
    #[cfg(test)]
    pub probe: Option<Arc<super::runtime::settings_test_probe::Probe>>,
    pub startup: Arc<Semaphore>,
    _permits: Box<dyn JobPermits>,
}

trait JobPermits: std::fmt::Debug + Send + Sync {}

#[derive(Debug)]
struct JobPermitPair {
    _room: OwnedSemaphorePermit,
    _global: OwnedSemaphorePermit,
}
impl JobPermits for JobPermitPair {}

impl WireSettingsJobLease {
    pub fn new(
        startup: Arc<Semaphore>,
        permits: (OwnedSemaphorePermit, OwnedSemaphorePermit),
    ) -> Self {
        Self {
            #[cfg(test)]
            probe: None,
            startup,
            _permits: Box::new(JobPermitPair {
                _room: permits.0,
                _global: permits.1,
            }),
        }
    }
}

pub(super) struct BeginWireSettings<Engine: RoomGame> {
    pub reply: SettingsReply,
    pub receiver: oneshot::Receiver<PreparedSettingsResult<Engine>>,
    pub control: PreparationControl,
    pub lease: Arc<WireSettingsJobLease>,
}

pub(super) enum WireSettingsPending<Engine: RoomGame> {
    Idle,
    InFlight(BeginWireSettings<Engine>),
}

pub(super) struct WireSettingsCompletion<Engine: RoomGame>(PreparedSettingsResult<Engine>);

impl<Engine: RoomGame> WireSettingsCompletion<Engine> {
    pub fn into_result(self) -> PreparedSettingsResult<Engine> {
        self.0
    }
}

impl<Engine: RoomGame> WireSettingsPending<Engine> {
    pub async fn wait(&mut self) -> WireSettingsCompletion<Engine> {
        match self {
            Self::Idle => std::future::pending().await,
            Self::InFlight(request) => WireSettingsCompletion(
                (&mut request.receiver)
                    .await
                    .unwrap_or(Err(SettingsPreparationError::Internal)),
            ),
        }
    }

    pub fn take(&mut self) -> Option<BeginWireSettings<Engine>> {
        match std::mem::replace(self, Self::Idle) {
            Self::Idle => None,
            Self::InFlight(request) => Some(request),
        }
    }
}
