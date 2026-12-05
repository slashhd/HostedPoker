//! Immutable prepared accounting and exact bank inventories; no public awards.

mod awards;
mod escrow;
#[cfg(test)]
mod tests;

use super::{betting::BettingPhase, pots::Pot, seating::SeatIndex, state::HandState};
use crate::engine::{
    cards::CardError,
    chips::{ChangeTable, ChipError, Inventory},
    errors::EngineError,
    ids::PlayerId,
    money::{ChipAmount, MoneyError},
    outcome::{GameOutcome, PayloadHash, PendingOutcome},
};

/// Initial preparation failures reject atomically; later planning failures keep
/// the accepted terminal frozen without publishing a payout.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SettlementError {
    /// A frozen hand violated a legal terminal or eligibility invariant.
    #[error("invalid settlement terminal")]
    InvalidTerminal,
    /// Each physical stack requires its matching prebuilt bank solver.
    #[error("missing prepared settlement solver")]
    MissingSolver,
    /// Bank reconstruction failed before any prepared result was published.
    #[error(transparent)]
    Chips(#[from] ChipError),
    /// Checked accounting arithmetic failed.
    #[error(transparent)]
    Money(#[from] MoneyError),
    /// Shared evaluator rejected the hand's cards.
    #[error(transparent)]
    Cards(#[from] CardError),
    /// Canonical accounting rejected inconsistent participant or value facts.
    #[error(transparent)]
    Accounting(#[from] EngineError),
}

/// Exact final balance prepared for one original physical seat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettledPlayer {
    pub(super) seat: SeatIndex,
    player_id: PlayerId,
    pub(super) stack: ChipAmount,
    pub(super) inventory: Option<Inventory>,
}

impl SettledPlayer {
    /// Frozen physical position, independent of canonical UUID ordering.
    #[must_use]
    pub const fn seat(&self) -> SeatIndex {
        self.seat
    }
    /// Dealt principal, including folders and players awaiting departure.
    #[must_use]
    pub const fn player_id(&self) -> PlayerId {
        self.player_id
    }
    /// Stack after all pot shares and unmatched refunds.
    #[must_use]
    pub const fn stack(&self) -> ChipAmount {
        self.stack
    }
    /// Exact prepared inventory; never recomputed when storage is retried.
    #[must_use]
    pub const fn inventory(&self) -> Option<&Inventory> {
        self.inventory.as_ref()
    }
}

/// Card-free accounting and bank preparation retained unchanged until exact commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedOutcome {
    accounting: PendingOutcome,
    pots: Vec<Pot>,
    players: Vec<SettledPlayer>,
}

impl GameOutcome for PreparedOutcome {
    fn settlement(&self) -> &PendingOutcome {
        &self.accounting
    }
}

impl PreparedOutcome {
    /// Independently resolved pots; refunds are only in the accounting records.
    #[must_use]
    pub fn pots(&self) -> &[Pot] {
        &self.pots
    }
    /// Prepared balances in frozen physical seat order.
    #[must_use]
    pub fn players(&self) -> &[SettledPlayer] {
        &self.players
    }
}

/// Accounting is captured once; only physical allocation can remain unfinished.
#[derive(Debug)]
pub(super) struct SettlementPlan {
    accounting: PendingOutcome,
    pots: Vec<Pot>,
    allocation: escrow::Allocation,
    failure: Option<SettlementError>,
}

#[derive(Debug)]
pub(super) enum TerminalPreparation {
    Ready(PreparedOutcome),
    Planning(Box<SettlementPlan>),
}

impl TerminalPreparation {
    pub(super) fn at_terminal(
        hand: &HandState,
        solvers: &[&ChangeTable],
        sliced: bool,
    ) -> Result<Option<Self>, SettlementError> {
        let terminal = match hand.betting().phase() {
            BettingPhase::Acting(_) => return Ok(None),
            BettingPhase::Complete(terminal) => terminal,
        };
        let (pots, results) = awards::distribute(hand, terminal)?;
        let allocation = escrow::Allocation::new(hand, &results, solvers)?;
        let accounting =
            PendingOutcome::new(hand.snapshot().clone(), results, &PayloadHash::sha256)?;
        let mut plan = SettlementPlan {
            accounting,
            pots,
            allocation,
            failure: None,
        };
        if sliced && !plan.allocation.ready() {
            return Ok(Some(Self::Planning(Box::new(plan))));
        }
        // Native consumers retain synchronous completion. Only the live bridge
        // opts into bounded continuations; it must not submit before Ready.
        loop {
            if let Some(outcome) = plan.advance(hand, solvers)? {
                return Ok(Some(Self::Ready(outcome)));
            }
        }
    }
}

impl SettlementPlan {
    pub(super) fn advance(
        &mut self,
        hand: &HandState,
        solvers: &[&ChangeTable],
    ) -> Result<Option<PreparedOutcome>, SettlementError> {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        match self.allocation.advance(hand, solvers) {
            Ok(players) => Ok(players.map(|players| PreparedOutcome {
                accounting: self.accounting.clone(),
                pots: self.pots.clone(),
                players,
            })),
            Err(error) => {
                // A failed continuation is retained, never restarted or exchanged.
                self.failure = Some(error.clone());
                Err(error)
            }
        }
    }
}
