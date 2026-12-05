use super::{actor::RoomActor, game::RoomGame};
use crate::engine::ids::PlayerId;

impl<Engine: RoomGame> RoomActor<Engine> {
    pub(super) fn connected(&self, player: PlayerId) -> bool {
        self.subscribers
            .iter()
            .filter_map(std::sync::Weak::upgrade)
            .any(|sink| sink.is_open() && sink.session.principal().player_id() == player)
    }

    pub(super) fn successor(&self, departing: PlayerId) -> Option<PlayerId> {
        self.members
            .iter()
            .filter(|(player, member)| **player != departing && member.active)
            .min_by_key(|(player, member)| {
                (
                    !self.connected(**player),
                    member.presence_order,
                    member.index,
                )
            })
            .map(|(player, _)| *player)
    }
}
