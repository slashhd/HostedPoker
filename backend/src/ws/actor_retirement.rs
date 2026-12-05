//! Actor-observed deliveries, bounded independently of the socket budget.
use super::{
    actor::RoomActor, commands::ActorError, delivery::Delivery, game::RoomGame,
    ingress::MembershipIdentity,
};
use crate::engine::ids::PlayerId;
use std::sync::{Arc, Weak};

// Matches the existing maximum subscriber set. Closed deliveries do not occupy slots.
const CAPACITY: usize = 512;

#[derive(Default)]
pub(super) struct MemberDeliveries(Vec<Weak<Delivery>>);

impl<Engine: RoomGame> RoomActor<Engine> {
    /// Called only on receipt of an admitted wire message, including rejected commands.
    /// The shared ingress gate puts every such receipt before its departure marker.
    pub(super) fn record_delivery(&mut self, delivery: &Arc<Delivery>) -> bool {
        let Some(gate) = delivery.membership(self.room.identity) else {
            return true;
        };
        let Some(member) = self.members.get_mut(&gate.identity.player) else {
            return true;
        };
        if member.ingress.identity != gate.identity {
            return true;
        }
        let deliveries = &mut member.deliveries.0;
        deliveries.retain(|sink| sink.upgrade().is_some_and(|sink| sink.is_open()));
        let weak = Arc::downgrade(delivery);
        if deliveries.iter().any(|sink| sink.ptr_eq(&weak)) {
            return true;
        }
        if deliveries.len() == CAPACITY {
            delivery.close_settings_binding(gate.identity);
            return false;
        }
        deliveries.push(weak);
        true
    }

    pub(super) fn retire_member_delivery(
        &mut self,
        player: PlayerId,
    ) -> Result<MembershipRetirement, ActorError> {
        let member = self.members.get_mut(&player).ok_or(ActorError::Invariant)?;
        let retirement = MembershipRetirement {
            identity: member.ingress.identity,
            deliveries: std::mem::take(&mut member.deliveries.0),
        };
        self.reject_departing_settings(retirement.identity);
        self.retire_result_voter(player);
        for sink in retirement.deliveries.iter().filter_map(Weak::upgrade) {
            sink.mark_retiring(retirement.identity);
        }
        // Detach before removal and before another binding can produce any room output.
        self.subscribers.retain(|sink| {
            sink.upgrade().is_some_and(|sink| {
                sink.is_open() && sink.session.principal().player_id() != player
            })
        });
        Ok(retirement)
    }
}

pub(super) struct MembershipRetirement {
    identity: MembershipIdentity,
    deliveries: Vec<Weak<Delivery>>,
}

impl MembershipRetirement {
    pub fn accept(&self, delivery: &Delivery, result: &crate::protocol::events::ServerMessage) {
        delivery.retirement_result(self.identity, result);
    }

    pub fn finish(mut self) {
        for sink in self.deliveries.drain(..).filter_map(|sink| sink.upgrade()) {
            sink.finish_retirement(self.identity);
        }
    }
}

impl Drop for MembershipRetirement {
    fn drop(&mut self) {
        // A failed engine release/publication must not strand a frozen healthy socket.
        for sink in self.deliveries.iter().filter_map(Weak::upgrade) {
            sink.close_settings_binding(self.identity);
        }
    }
}
