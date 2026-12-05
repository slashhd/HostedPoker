//! Explicit departure changes hand eligibility, never roster ownership or balances.

use super::{BettingError, BettingPhase, progress};
use crate::engine::{
    chips::ChangeTable, ids::PlayerId, nlhe::state::NlheState, types::PlayerStatus,
};

/// Whether the preexisting action opportunity, including its absence, survives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionOpportunity {
    /// Keep the existing turn metadata exactly; no new action opportunity exists.
    Preserved,
    /// Legal progression replaced or cleared the turn, even if its actor recurs.
    Replaced,
}

/// Hand-only departure classification; no variant releases or retires a seat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepartureOutcome {
    /// An active participant surrendered eligibility with this turn disposition.
    Folded(ActionOpportunity),
    /// A prior fold needs no further action.
    AlreadyFolded,
    /// All-in contributions and pot eligibility remain live.
    AllIn,
    /// A known roster participant is not in the current dealt snapshot.
    Undealt,
    /// Betting has ended; the active survivor and prepared result remain frozen.
    Frozen,
}

impl DepartureOutcome {
    /// Turn disposition, independent of whether the same principal acts next.
    #[must_use]
    pub const fn opportunity(self) -> ActionOpportunity {
        match self {
            Self::Folded(opportunity) => opportunity,
            Self::AlreadyFolded | Self::AllIn | Self::Undealt | Self::Frozen => {
                ActionOpportunity::Preserved
            }
        }
    }
}

impl NlheState {
    /// Folds an active explicit leaver, in or out of turn, without removing a seat.
    /// The owning room authorizes the principal and supplies prebuilt bank solvers.
    /// Frozen results, all-in eligibility and next-hand metadata are never edited.
    /// # Errors
    /// Unknown principals and failed progression or settlement reject atomically.
    pub fn depart_hand(
        &mut self,
        principal: PlayerId,
        settlement_solvers: &[&ChangeTable],
    ) -> Result<DepartureOutcome, BettingError> {
        if !self
            .seats
            .iter()
            .flatten()
            .any(|player| player.participant().player_id() == principal)
        {
            return Err(BettingError::UnknownPlayer);
        }
        let dealt = self.hand.as_ref().and_then(|hand| {
            hand.players
                .iter()
                .position(|player| player.participant.player_id() == principal)
                .map(|index| (hand, index))
        });
        let Some((hand, index)) = dealt else {
            return Ok(DepartureOutcome::Undealt);
        };
        let player = hand.players.get(index).ok_or(BettingError::UnknownPlayer)?;
        match player.status {
            PlayerStatus::Folded => return Ok(DepartureOutcome::AlreadyFolded),
            PlayerStatus::AllIn => return Ok(DepartureOutcome::AllIn),
            PlayerStatus::Active => {}
        }
        match hand.betting.phase() {
            BettingPhase::Complete(_) => return Ok(DepartureOutcome::Frozen),
            BettingPhase::Acting(_) => {}
        }
        let mut players = hand.players.clone();
        let leaver = players.get_mut(index).ok_or(BettingError::UnknownPlayer)?;
        leaver.status = PlayerStatus::Folded;
        let mut candidate = hand.transaction_copy();
        let opportunity = if hand.betting.preserves_opportunity(&players) {
            candidate.players = players;
            ActionOpportunity::Preserved
        } else {
            progress(&mut candidate, players, hand.betting)?;
            ActionOpportunity::Replaced
        };
        self.accept_terminal(&candidate, settlement_solvers)?;
        self.hand = Some(candidate);
        Ok(DepartureOutcome::Folded(opportunity))
    }
}
