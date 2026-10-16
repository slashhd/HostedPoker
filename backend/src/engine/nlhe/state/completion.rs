use super::NlheState;
use crate::engine::{
    errors::EngineError,
    money::ChipAmount,
    nlhe::settlement::PreparedOutcome,
    outcome::{GameOutcome, OutcomeIdentity},
    participants::Participant,
};

impl NlheState {
    /// Trusted storage input, not a recipient projection or a finalized result.
    #[must_use]
    pub const fn pending_outcome(&self) -> Option<&PreparedOutcome> {
        self.lifecycle.pending()
    }

    /// The exact prepared result eligible for publication after storage approval.
    #[must_use]
    pub const fn committed_outcome(&self) -> Option<&PreparedOutcome> {
        self.lifecycle.committed()
    }

    /// Publishes prepared balances once after the caller verifies durable success.
    /// Identity equality is not authorization: only a trusted storage receipt may call this.
    /// No evaluator or bank solver runs here. Next-hand reservations remain untouched.
    /// # Errors
    /// Premature, wrong, stale or repeated receipts reject without any mutation.
    pub fn commit_outcome(&mut self, identity: OutcomeIdentity) -> Result<(), EngineError> {
        let pending = self
            .lifecycle
            .pending()
            .ok_or(EngineError::OutcomeNotPending)?;
        if pending.settlement().identity() != identity {
            return Err(EngineError::OutcomeIdentityMismatch);
        }
        let result = crate::engine::nlhe::view::CommittedResult::from_committed(pending)?;
        let hand = self.hand.as_mut().ok_or(EngineError::HandNotPlaying)?;
        let mut players = hand.players.clone();
        let mut seats = self.seats.clone();
        for (player, prepared) in players.iter_mut().zip(pending.players()) {
            player.stack = prepared.stack();
            player.inventory = prepared.inventory().cloned();
            player.committed = ChipAmount::ZERO;
            player.street_committed = ChipAmount::ZERO;
            let seat = seats
                .get_mut(prepared.seat().value())
                .and_then(Option::as_mut)
                .ok_or(EngineError::ParticipantSnapshotMismatch)?;
            seat.participant = Participant::new(
                player.participant.player_id(),
                player.participant.user_id(),
                prepared.stack(),
            );
            seat.inventory = prepared.inventory().cloned();
        }
        self.lifecycle.commit(identity)?;
        self.last_result = Some(result);
        hand.players = players;
        self.seats = seats;
        self.previous = Some(hand.positions);
        Ok(())
    }
}
