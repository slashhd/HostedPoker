use super::{HandState, NlheState};
use crate::engine::{
    chips::{ChangeTable, Inventory},
    errors::EngineError,
    money::ChipAmount,
    nlhe::settlement::{PreparedOutcome, SettlementError, TerminalPreparation},
    outcome::{GameOutcome, OutcomeIdentity},
    participants::Participant,
};

impl NlheState {
    /// The production bridge opts in before the first hand. Native constructors
    /// remain synchronous; this cannot change mode on an existing hand.
    pub(crate) const fn enable_sliced_settlement(&mut self) {
        if self.hand.is_none() {
            self.sliced_settlement = true;
        }
    }

    /// Includes failed planning: the hand remains frozen until repaired externally.
    pub(crate) const fn settlement_planning(&self) -> bool {
        self.settlement_plan.is_some()
    }

    /// Advances one bounded search slice. Only true announces a newly prepared
    /// payout. Errors leave the terminal hand and all spendable balances frozen.
    pub(crate) fn advance_settlement(
        &mut self,
        solvers: &[&ChangeTable],
    ) -> Result<bool, SettlementError> {
        let Some(plan) = &mut self.settlement_plan else {
            return Ok(false);
        };
        let hand = self.hand.as_ref().ok_or(SettlementError::InvalidTerminal)?;
        // HandLifecycle has no unprepared result phase. Keep its playing snapshot
        // private until physical preparation completes; betting is already terminal.
        if self.lifecycle.playing()? != hand.snapshot() {
            return Err(EngineError::ParticipantSnapshotMismatch.into());
        }
        let Some(outcome) = plan.advance(hand, solvers)? else {
            return Ok(false);
        };
        self.lifecycle.resolve(outcome)?;
        self.settlement_plan = None;
        Ok(true)
    }

    pub(in crate::engine::nlhe) fn accept_terminal(
        &mut self,
        candidate: &HandState,
        solvers: &[&ChangeTable],
    ) -> Result<(), SettlementError> {
        match TerminalPreparation::at_terminal(candidate, solvers, self.sliced_settlement)? {
            Some(TerminalPreparation::Ready(outcome)) => self.lifecycle.resolve(outcome)?,
            Some(TerminalPreparation::Planning(plan)) => {
                if self.lifecycle.playing()? != candidate.snapshot() {
                    return Err(EngineError::ParticipantSnapshotMismatch.into());
                }
                self.settlement_plan = Some(plan);
            }
            None => {}
        }
        Ok(())
    }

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
            player.contribution_inventory = player.inventory.as_ref().map(Inventory::empty);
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
