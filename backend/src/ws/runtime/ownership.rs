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
        let mut owner = match self.room.owner.lock() {
            Ok(owner) => owner,
            Err(poisoned) => poisoned.into_inner(),
        };
        owner.state = OwnerState::Stopped;
        drop(owner);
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
    pub _retirement: Retirement,
    pub abort: AbortHandle,
    pub settlements: mpsc::Receiver<SettlementRequest>,
    pub _permit: OwnedSemaphorePermit,
}

#[derive(Debug, Default)]
pub(super) struct State {
    pub tasks: JoinSet<Result<(), ActorError>>,
    pub entries: Vec<Entry>,
}

impl State {
    pub fn reap(&mut self) -> Result<(), RuntimeError> {
        while let Some(result) = self.tasks.try_join_next() {
            result??;
        }
        self.entries
            .retain(|entry| !entry.abort.is_finished() || !entry.settlements.is_empty());
        Ok(())
    }
}
