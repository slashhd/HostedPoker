use super::{RoomRegistry, RuntimeError};
use crate::ws::{
    RoomHandle, commands::ActorError, ownership::OwnerState, settlement_port::SettlementRequest,
};
use tokio::{
    sync::{OwnedSemaphorePermit, mpsc},
    task::{AbortHandle, JoinSet},
};

#[derive(Debug)]
pub(super) struct Retirement {
    registry: RoomRegistry,
    room: std::sync::Arc<crate::ws::handle::Room>,
}

impl Retirement {
    pub(super) fn new(registry: RoomRegistry, handle: &RoomHandle) -> Self {
        Self {
            registry,
            room: std::sync::Arc::clone(&handle.room),
        }
    }
}

impl Drop for Retirement {
    fn drop(&mut self) {
        match self.room.owner.lock() {
            Ok(mut owner) => {
                if !matches!(owner.state, OwnerState::IntentionalClosed { .. }) {
                    owner.state = OwnerState::Stopped;
                }
            }
            Err(poisoned) => poisoned.into_inner().state = OwnerState::Stopped,
        }
        let mut state = match self.registry.state.lock() {
            Ok(state) => state,
            Err(poisoned) => poisoned.into_inner(),
        };
        if state
            .rooms
            .get(&self.room.identity.room_id)
            .is_some_and(|room| room.identity == self.room.identity)
        {
            state.rooms.remove(&self.room.identity.room_id);
            state.codes.remove(&self.room.code);
        }
        drop(state);
        self.room.notify_lobby();
    }
}

#[derive(Debug)]
pub(super) struct Entry {
    pub actor: crate::ws::mailbox::ActorHandle<crate::ws::nlhe::NlheGame>,
    pub settings_slot: std::sync::Arc<tokio::sync::Semaphore>,
    pub retirement: Retirement,
    pub abort: AbortHandle,
    pub settlements: mpsc::Receiver<SettlementRequest>,
    pub _permit: OwnedSemaphorePermit,
}

impl Entry {
    pub fn matches(&self, member: &RoomHandle) -> bool {
        self.retirement.room.identity == member.identity()
            && std::sync::Arc::ptr_eq(&self.retirement.room, &member.room)
    }
}

#[derive(Debug, Default)]
pub(super) struct State {
    pub durable: Option<super::durable::Durable>,
    #[cfg(test)]
    pub probe: Option<std::sync::Arc<super::settings_test_probe::Probe>>,
    pub settings_jobs: Vec<super::settings_jobs::SettingsJob>,
    pub tasks: JoinSet<Result<(), ActorError>>,
    pub entries: Vec<Entry>,
}

impl State {
    pub fn reap(&mut self) -> Result<(), RuntimeError> {
        while let Some(result) = self.tasks.try_join_next() {
            result??;
        }
        let ledger = self
            .durable
            .as_ref()
            .map(|durable| durable.ledger.lock())
            .transpose()
            .map_err(|_| RuntimeError::Stopped)?;
        self.entries.retain(|entry| {
            !entry.abort.is_finished()
                || !entry.settlements.is_empty()
                || ledger
                    .as_ref()
                    .is_some_and(|ledger| ledger.retains(entry.retirement.room.identity))
        });
        Ok(())
    }
}
