use super::{RoomHandle, outbound::OutboundQueue};
use super::{
    RoomIdentity,
    delivery_binding::{Authority, Binding},
};
use crate::engine::money::Revision;
use crate::{auth::SessionLease, protocol::events::ServerMessage};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};
use tokio::sync::Notify;

#[derive(Debug, Default)]
struct Pending {
    queue: OutboundQueue,
    binding: Binding,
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
        if !self.is_open() {
            self.close();
            return false;
        }
        if pending.binding.matches(room.identity()) {
            return true;
        }
        match (&pending.binding, pending.binding.authority()) {
            (Binding::Unbound, _) | (Binding::Active(_), Authority::Retired(_)) => {}
            (Binding::Active(_) | Binding::Closing(_), _) => {
                self.close();
                return false;
            }
        }
        pending.binding = Binding::Active(room);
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
        drop(pending);
        self.ready.notify_one();
    }

    pub fn settings_result(&self, identity: RoomIdentity, message: &ServerMessage) {
        let mut pending = match self.pending.lock() {
            Ok(pending) => pending,
            Err(poisoned) => {
                if poisoned.into_inner().binding.matches(identity) {
                    self.close();
                }
                return;
            }
        };
        if !pending.binding.matches(identity) {
            return;
        }
        if !self.is_open()
            || !matches!(pending.binding, Binding::Active(_))
            || !matches!(pending.binding.authority(), Authority::Live)
        {
            self.close();
            return;
        }
        if pending.queue.try_push(message).is_err() {
            self.close();
        }
        drop(pending);
        self.ready.notify_one();
    }

    pub fn close_settings_binding(&self, identity: RoomIdentity) {
        let pending = match self.pending.lock() {
            Ok(pending) => pending,
            Err(poisoned) => poisoned.into_inner(),
        };
        if pending.binding.matches(identity) {
            self.close();
        }
    }

    pub fn pop(&self) -> Option<String> {
        if !self.is_open() {
            return None;
        }
        let Ok(mut pending) = self.pending.lock() else {
            self.close();
            return None;
        };
        let authority = pending.binding.authority();
        match authority {
            Authority::Invalid => {
                self.close();
                return None;
            }
            Authority::Live | Authority::Retired(_) => {}
        }
        if matches!(pending.binding, Binding::Closing(_)) {
            return None;
        }
        if matches!(authority, Authority::Retired(_)) {
            pending.binding = Binding::Unbound;
        }
        pending.queue.pop_front()
    }

    pub fn mark_closing(&self, identity: RoomIdentity) {
        let Ok(mut pending) = self.pending.lock() else {
            self.close();
            return;
        };
        if !self.is_open() {
            self.close();
            return;
        }
        if pending.binding.matches(identity) {
            match pending.binding.authority() {
                Authority::Live => {
                    if let Binding::Active(room) = &pending.binding {
                        pending.binding = Binding::Closing(room.clone());
                    }
                }
                Authority::Invalid | Authority::Retired(_) => self.close(),
            }
        }
    }

    pub fn finish_close(&self, identity: RoomIdentity, revision: Revision) {
        let Ok(mut pending) = self.pending.lock() else {
            self.close();
            return;
        };
        if !self.is_open() {
            self.close();
            return;
        }
        if !pending.binding.matches(identity) {
            return;
        }
        if !matches!(pending.binding, Binding::Closing(_))
            || !matches!(pending.binding.authority(), Authority::Retired(actual) if actual == revision)
        {
            self.close();
            return;
        }
        if pending
            .queue
            .try_push(&ServerMessage::RoomClosed {
                protocol_version: crate::protocol::dto::counts::V1,
                room_id: identity.room_id.into(),
                incarnation_id: identity.incarnation_id.into(),
                revision: revision.into(),
            })
            .is_err()
        {
            self.close();
            return;
        }
        pending.binding = Binding::Unbound;
        self.ready.notify_one();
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
#[path = "delivery_close_tests.rs"]
mod close_tests;
#[cfg(test)]
#[path = "delivery_rebind_tests.rs"]
mod rebind_tests;
#[cfg(test)]
#[path = "delivery_tests.rs"]
mod tests;
