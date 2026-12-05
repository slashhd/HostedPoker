use super::{FakeGame, backend};
use backend::engine::{
    errors::EngineError, ids::PlayerId, money::ChipAmount, participants::Participant,
};

impl FakeGame {
    pub(super) fn rebuy_seat(
        &mut self,
        player: PlayerId,
        amount: ChipAmount,
    ) -> Result<(), EngineError> {
        let source = self
            .seats
            .get(&player)
            .ok_or(EngineError::UnknownParticipant(player))?;
        if self.lifecycle.playing().is_ok() || self.lifecycle.pending().is_some() {
            return Err(EngineError::HandInProgress);
        }
        if source.participant.starting_stack() != ChipAmount::ZERO {
            return Err(EngineError::IllegalAction);
        }
        let circulating = self
            .seats
            .values()
            .try_fold(ChipAmount::ZERO, |total, seat| {
                total.checked_add(seat.participant.starting_stack())
            })?;
        let inventory = match &source.inventory {
            None => self
                .chips
                .validate_admission(amount, circulating)
                .map(|()| None),
            Some(_) => self.chips.admit(amount, circulating).map(Some),
        }
        .map_err(|_| EngineError::IllegalAction)?;
        let mut replacement = source.clone();
        replacement.participant = Participant::new(player, source.participant.user_id(), amount);
        replacement.inventory = inventory;
        self.seats.insert(player, replacement);
        Ok(())
    }
}
