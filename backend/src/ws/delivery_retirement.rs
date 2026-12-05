use super::{Authority, Binding, Delivery};
use crate::ws::ingress::MembershipIdentity;

impl Delivery {
    /// Only the exact frozen membership may append its final leave result.
    pub fn retirement_result(
        &self,
        identity: MembershipIdentity,
        result: &crate::protocol::events::ServerMessage,
    ) {
        let Ok(mut pending) = self.pending.lock() else {
            self.close();
            return;
        };
        if !matches!(&pending.binding, Binding::Retiring(member) if member.gate.identity == identity)
        {
            return;
        }
        if !self.is_open() || pending.queue.try_push(result).is_err() {
            self.close();
        }
    }

    /// Freezes this exact membership's queue while its authority is still live.
    /// No owner or ingress lock may be held by the caller.
    pub fn mark_retiring(&self, identity: MembershipIdentity) {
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
        if !self.is_open() || !matches!(pending.binding.authority(), Authority::Live) {
            self.close();
            return;
        }
        match &pending.binding {
            Binding::Active(member) => pending.binding = Binding::Retiring(member.clone()),
            Binding::Closing(_) => self.close(),
            Binding::Unbound | Binding::Retired(_) | Binding::Retiring(_) => {}
        }
    }

    /// Completes the actor's handoff after removal, without a native wire ACK or terminal.
    pub fn finish_retirement(&self, identity: MembershipIdentity) {
        let mut pending = match self.pending.lock() {
            Ok(pending) => pending,
            Err(poisoned) => {
                if poisoned.into_inner().binding.matches(identity) {
                    self.close();
                }
                return;
            }
        };
        if !matches!(&pending.binding, Binding::Retiring(member) if member.gate.identity == identity)
        {
            return;
        }
        if !self.is_open() {
            self.close();
            return;
        }
        pending.queue.seal_pending();
        pending.binding = Binding::Retired(identity);
        drop(pending);
        self.ready.notify_one();
    }
}
