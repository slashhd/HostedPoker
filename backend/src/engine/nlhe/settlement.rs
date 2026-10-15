//! Immutable prepared accounting and exact bank inventories; no public awards.

mod awards;

use super::{betting::BettingPhase, pots::Pot, seating::SeatIndex, state::HandState};
use crate::engine::{
    cards::CardError,
    chips::{ChangeTable, ChipError, Inventory},
    errors::EngineError,
    ids::PlayerId,
    money::{ChipAmount, MoneyError},
    outcome::{GameOutcome, PayloadHash, PendingOutcome},
};

/// Preparation failures leave the action, board, chips and lifecycle unchanged.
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

    pub(super) fn at_terminal(
        hand: &HandState,
        solvers: &[&ChangeTable],
    ) -> Result<Option<Self>, SettlementError> {
        let terminal = match hand.betting().phase() {
            BettingPhase::Acting(_) => return Ok(None),
            BettingPhase::Complete(terminal) => terminal,
        };
        let (pots, results) = awards::distribute(hand, terminal)?;
        let players = hand
            .players()
            .iter()
            .zip(&results)
            .map(|(player, result)| {
                let inventory = match player.inventory() {
                    None => None,
                    Some(inventory) => {
                        let solver = solvers
                            .iter()
                            .find(|solver| solver.denominations() == inventory.denominations())
                            .ok_or(SettlementError::MissingSolver)?;
                        Some(
                            inventory
                                .credit(result.award().checked_add(result.refund())?, solver)?,
                        )
                    }
                };
                Ok(SettledPlayer {
                    seat: player.seat(),
                    player_id: result.player_id(),
                    stack: result.end_stack(),
                    inventory,
                })
            })
            .collect::<Result<Vec<_>, SettlementError>>()?;
        let accounting =
            PendingOutcome::new(hand.snapshot().clone(), results, &PayloadHash::sha256)?;
        Ok(Some(Self {
            accounting,
            pots,
            players,
        }))
    }
}
