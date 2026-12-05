use super::{Authority, Binding, Delivery, RoomIdentity, ServerMessage};
use crate::ws::{delivery_binding::BindingKey, ingress::IngressGate};
use std::sync::Arc;

impl Delivery {
    pub fn membership(&self, identity: RoomIdentity) -> Option<Arc<IngressGate>> {
        let pending = self.pending.lock().ok()?;
        pending
            .binding
            .membership()
            .filter(|gate| gate.identity.room == identity)
            .map(Arc::clone)
    }

    pub fn settings_result(&self, identity: impl Into<BindingKey>, message: &ServerMessage) {
        let identity = identity.into();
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

    pub fn close_settings_binding(&self, identity: impl Into<BindingKey>) {
        let pending = match self.pending.lock() {
            Ok(pending) => pending,
            Err(poisoned) => poisoned.into_inner(),
        };
        if pending.binding.matches(identity) {
            self.close();
        }
    }
}
