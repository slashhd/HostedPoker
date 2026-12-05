use super::{actor::RoomActor, commands::ActorError, game::RoomGame, runtime::PlanningHand};

impl<Engine: RoomGame> RoomActor<Engine> {
    pub(super) fn settlement_unresolved(&self) -> bool {
        self.engine.settlement_planning() || self.engine.pending_outcome().is_some()
    }

    pub(super) fn retain_planning(&self) -> Result<(), ActorError> {
        if self.engine.settlement_planning()
            && let Some(ledger) = &self.completion_ledger
        {
            ledger
                .lock()
                .map_err(|_| ActorError::Invariant)?
                .record_planning(PlanningHand {
                    room: self.room.identity,
                    hand: self.hand.ok_or(ActorError::Invariant)?,
                })?;
        }
        Ok(())
    }

    pub(super) fn advance_settlement(&mut self) -> Result<(), ActorError> {
        self.retain_planning()?;
        if self.engine.advance_settlement()? {
            self.submit_settlement()?;
        }
        Ok(())
    }
}
