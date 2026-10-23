use super::{RoomHandle, outbound::OutboundQueue};
use crate::{auth::SessionLease, protocol::events::ServerMessage};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};
use tokio::sync::Notify;

#[derive(Debug, Default)]
struct Pending {
    queue: OutboundQueue,
    room: Option<RoomHandle>,
}

#[derive(Debug)]
pub(super) struct Delivery {
    pending: Mutex<Pending>,
    pub session: SessionLease,
    open: AtomicBool,
    pub ready: Notify,
}

impl Delivery {
    pub fn new(session: SessionLease) -> Self {
        Self {
            pending: Mutex::default(),
            session,
            open: AtomicBool::new(true),
            ready: Notify::new(),
        }
    }

    pub fn is_open(&self) -> bool {
        self.open.load(Ordering::Acquire) && self.session.is_valid()
    }

    pub fn bind(&self, room: RoomHandle) -> bool {
        let Ok(mut pending) = self.pending.lock() else {
            self.close();
            return false;
        };
        if pending
            .room
            .as_ref()
            .is_some_and(|old| old.identity() != room.identity())
        {
            self.close();
            return false;
        }
        pending.room = Some(room);
        true
    }

    pub fn push(&self, message: &ServerMessage) {
        if !self.is_open() {
            self.close();
            return;
        }
        let Ok(mut pending) = self.pending.lock() else {
            self.close();
            return;
        };
        if pending.queue.try_push(message).is_err() {
            self.close();
        }
        self.ready.notify_one();
    }

    pub fn pop(&self) -> Option<String> {
        if !self.is_open() {
            return None;
        }
        let (room, message) = {
            let Ok(mut pending) = self.pending.lock() else {
                self.close();
                return None;
            };
            (pending.room.clone(), pending.queue.pop_front())
        };
        if room.as_ref().is_some_and(|room| room.seat().is_err()) {
            self.close();
            return None;
        }
        message
    }

    pub fn push_lobby(&self, batch: &super::lobby_parts::LobbyBatch) {
        if !self.is_open() {
            self.close();
            return;
        }
        let Ok(mut pending) = self.pending.lock() else {
            self.close();
            return;
        };
        if pending.queue.try_push_lobby(batch).is_err() {
            self.close();
        }
        self.ready.notify_one();
    }

    pub fn close(&self) {
        self.open.store(false, Ordering::Release);
        self.ready.notify_one();
    }
}

impl Drop for Delivery {
    fn drop(&mut self) {
        if let Ok(pending) = self.pending.get_mut() {
            pending.queue.close();
        }
    }
}

#[cfg(test)]
#[path = "delivery_tests.rs"]
mod tests;
