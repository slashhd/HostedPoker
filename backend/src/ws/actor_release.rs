//! Post-commit release keeps leases alive through the completion publication.
use super::{
    actor::{ActorMember, RoomActor},
    commands::ActorError,
    game::RoomGame,
};

impl<Engine: RoomGame> RoomActor<Engine> {
    pub(super) fn release_retired_members(&mut self) -> Result<Vec<ActorMember>, ActorError> {
        let retiring = self
            .members
            .iter()
            .filter(|(_, member)| !member.active)
            .map(|(player, _)| Ok((*player, self.engine.balance(*player)?)))
            .collect::<Result<Vec<_>, ActorError>>()?;
        let circulating = retiring
            .iter()
            .try_fold(self.circulating, |total, (_, balance)| {
                total
                    .checked_sub(balance.stack)
                    .map_err(|_| ActorError::Invariant)
            })?;
        let mut removed = Vec::with_capacity(retiring.len());
        for (player, expected) in retiring {
            let released = self.engine.release(player)?;
            if released.stack != expected.stack || released.inventory != expected.inventory {
                return Err(ActorError::Invariant);
            }
            removed.push(self.members.remove(&player).ok_or(ActorError::Invariant)?);
        }
        self.circulating = circulating;
        Ok(removed)
    }
}
