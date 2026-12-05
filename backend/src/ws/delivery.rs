use super::{
    RoomIdentity,
    delivery_binding::{Authority, Binding},
};
use super::{ingress::MemberIngress, outbound::OutboundQueue};
use crate::engine::money::Revision;
use crate::{auth::SessionLease, protocol::events::ServerMessage};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};
use tokio::sync::Notify;

#[path = "delivery_settings.rs"]
mod settings;

#[path = "delivery_retirement.rs"]
mod retirement;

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

    #[cfg(test)]
    pub fn bind(&self, room: super::RoomHandle) -> bool {
        MemberIngress::new(room).is_ok_and(|member| self.bind_member(member))
    }

    pub fn bind_member(&self, room: MemberIngress) -> bool {
        let Ok(mut pending) = self.pending.lock() else {
            self.close();
            return false;
        };
        if !self.is_open() {
            self.close();
            return false;
        }
        if matches!(pending.binding, Binding::Retiring(_)) {
            return false;
        }
        if let Binding::Retired(identity) = pending.binding
            && identity == room.gate.identity
        {
            return false;
        }
        if pending.binding.matches(room.gate.identity) {
            return true;
        }
        match (&pending.binding, pending.binding.authority()) {
            (Binding::Unbound | Binding::Retired(_), _)
            | (Binding::Active(_), Authority::Retired(_)) => {}
            (Binding::Active(_) | Binding::Closing(_) | Binding::Retiring(_), _) => {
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

    pub fn pop(&self) -> Option<String> {
        if !self.is_open() {
            return None;
        }
        let Ok(mut pending) = self.pending.lock() else {
            self.close();
            return None;
        };
        if matches!(pending.binding, Binding::Retiring(_)) {
            return None;
        }
        let authority = pending.binding.authority();
        match authority {
            Authority::Invalid => {
                self.close();
                return None;
            }
            Authority::Live | Authority::Retired(_) | Authority::Draining => {}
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
                Authority::Invalid | Authority::Retired(_) | Authority::Draining => self.close(),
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
