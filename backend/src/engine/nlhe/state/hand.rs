//! Frozen hand facts and separate street/whole-hand contribution accounting.

use super::StartError;
use crate::engine::nlhe::{
    betting::BettingRound,
    deal::Deal,
    seating::{Positions, SeatIndex, SeatedPlayer},
};
use crate::engine::{
    chips::{ChangeTable, Inventory, Payment},
    money::ChipAmount,
    participants::{HandStart, Participant},
    types::PlayerStatus,
};

/// A dealt player's authoritative chips and retained hand contributions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandPlayer {
    pub(in crate::engine::nlhe) seat: SeatIndex,
    pub(in crate::engine::nlhe) participant: Participant,
    pub(in crate::engine::nlhe) stack: ChipAmount,
    pub(in crate::engine::nlhe) inventory: Option<Inventory>,
    pub(in crate::engine::nlhe) contribution_inventory: Option<Inventory>,
    pub(in crate::engine::nlhe) committed: ChipAmount,
    pub(in crate::engine::nlhe) street_committed: ChipAmount,
    pub(in crate::engine::nlhe) status: PlayerStatus,
    pub(in crate::engine::nlhe) last_acted_wager: Option<ChipAmount>,
}

impl HandPlayer {
    pub(super) fn new(seat: SeatIndex, player: &SeatedPlayer) -> Self {
        Self {
            seat,
            participant: player.participant(),
            stack: player.participant().starting_stack(),
            inventory: player.inventory().cloned(),
            contribution_inventory: player.inventory().map(Inventory::empty),
            committed: ChipAmount::ZERO,
            street_committed: ChipAmount::ZERO,
            status: PlayerStatus::Active,
            last_acted_wager: None,
        }
    }

    pub(super) fn post_blind(
        &mut self,
        blind: ChipAmount,
        solvers: &[&ChangeTable],
    ) -> Result<(), StartError> {
        let debit = self.stack.min(blind);
        let remaining = self.stack.checked_sub(debit)?;
        let (inventory, contribution) = match &self.inventory {
            Some(chips) => {
                let solver = solvers
                    .iter()
                    .find(|table| table.denominations() == chips.denominations())
                    .ok_or(StartError::MissingSolver)?;
                let (remaining, paid) = chips.transfer(Payment::Automatic(debit), solver)?;
                let contribution = self
                    .contribution_inventory
                    .as_ref()
                    .ok_or(crate::engine::chips::ChipError::InventoryMismatch)?
                    .merge(&paid)?;
                (Some(remaining), Some(contribution))
            }
            None => (None, None),
        };
        self.stack = remaining;
        self.inventory = inventory;
        self.contribution_inventory = contribution;
        self.committed = self.committed.checked_add(debit)?;
        self.street_committed = self.committed;
        if remaining == ChipAmount::ZERO {
            self.status = PlayerStatus::AllIn;
        }
        Ok(())
    }

    /// Stable physical seat, separate from accounting UUID order.
    #[must_use]
    pub const fn seat(&self) -> SeatIndex {
        self.seat
    }
    /// Frozen principal/account and pre-blind stack for this physical seat.
    #[must_use]
    pub const fn participant(&self) -> Participant {
        self.participant
    }
    /// Authoritative remaining numeric stack during this hand.
    #[must_use]
    pub const fn stack(&self) -> ChipAmount {
        self.stack
    }
    /// Exact remaining physical inventory, if enabled.
    #[must_use]
    pub const fn inventory(&self) -> Option<&Inventory> {
        self.inventory.as_ref()
    }
    /// Exact chips retained from this player's payments until committed settlement.
    #[must_use]
    pub const fn contribution_inventory(&self) -> Option<&Inventory> {
        self.contribution_inventory.as_ref()
    }
    /// Whole-hand contribution, including folded and unmatched amounts held for settlement.
    #[must_use]
    pub const fn committed(&self) -> ChipAmount {
        self.committed
    }
    /// Current-street contribution; targets never include earlier streets.
    #[must_use]
    pub const fn street_committed(&self) -> ChipAmount {
        self.street_committed
    }
    /// Active, folded, or all-in; folded contributions remain in the hand.
    #[must_use]
    pub const fn status(&self) -> PlayerStatus {
        self.status
    }
    /// None after blind posting, which never consumes voluntary raise rights.
    #[must_use]
    pub const fn last_acted_wager(&self) -> Option<ChipAmount> {
        self.last_acted_wager
    }
}

/// Authoritative dealt hand. Membership changes cannot alter its owned snapshot.
#[derive(Debug)]
pub struct HandState {
    pub(in crate::engine::nlhe) snapshot: HandStart,
    pub(in crate::engine::nlhe) positions: Positions,
    pub(in crate::engine::nlhe) players: Vec<HandPlayer>,
    pub(in crate::engine::nlhe) deal: Deal,
    pub(in crate::engine::nlhe) betting: BettingRound,
}

impl HandState {
    pub(in crate::engine::nlhe) fn transaction_copy(&self) -> Self {
        Self {
            snapshot: self.snapshot.clone(),
            positions: self.positions,
            players: self.players.clone(),
            deal: self.deal.transaction_copy(),
            betting: self.betting,
        }
    }

    /// Current authoritative betting state, excluding settlement results.
    #[must_use]
    pub const fn betting(&self) -> &BettingRound {
        &self.betting
    }
    /// Every dealt principal/user and stack before blinds, in accounting order.
    #[must_use]
    pub const fn snapshot(&self) -> &HandStart {
        &self.snapshot
    }
    /// Successful hand's button/blind anchors for the next committed hand.
    #[must_use]
    pub const fn positions(&self) -> Positions {
        self.positions
    }
    /// Players in ascending physical seat order, not UUID order.
    #[must_use]
    pub fn players(&self) -> &[HandPlayer] {
        &self.players
    }
    /// Looks up a dealt participant by its stable seat.
    /// # Errors
    /// Rejects vacant, reserved or otherwise undealt seats.
    pub fn player(&self, seat: SeatIndex) -> Result<&HandPlayer, StartError> {
        self.players
            .iter()
            .find(|player| player.seat == seat)
            .ok_or(StartError::UnknownSeat)
    }
    /// Trusted private dealing state; never serialize or broadcast this accessor.
    #[must_use]
    pub const fn deal(&self) -> &Deal {
        &self.deal
    }
    /// Exact remaining stacks plus all whole-hand contributions.
    /// # Errors
    /// Returns checked money overflow rather than wrapping.
    pub fn total_value(&self) -> Result<ChipAmount, StartError> {
        self.players
            .iter()
            .try_fold(ChipAmount::ZERO, |total, player| {
                Ok(total
                    .checked_add(player.stack)?
                    .checked_add(player.committed)?)
            })
    }
}
