//! Value-preserving virtual-bank payments and exchanges.

use super::{ChangeTable, ChipError, CirculatingCap, Denominations};
use crate::engine::money::ChipAmount;

#[path = "transfer.rs"]
mod transfer;

/// An incremental debit, optionally paid with ascending denomination counts.
#[derive(Debug, Clone, Copy)]
pub enum Payment<'a> {
    /// Spend owned chips, with change from the bank only when needed.
    Automatic(ChipAmount),
    /// Remove these owned chips and return exact overpayment change.
    Manual {
        /// Additional debit, not the total street commitment.
        debit: ChipAmount,
        /// Counts aligned to the inventory's sorted denomination values.
        counts: &'a [u32],
    },
}

/// Checked physical stack; the stack value is derived from its exact counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inventory {
    denominations: Denominations,
    counts: Vec<u32>,
    value: ChipAmount,
    cap: CirculatingCap,
}

impl Inventory {
    /// Parses counts aligned with the ascending denomination values.
    /// # Errors
    /// Rejects a count-length mismatch, overflow or value above the room cap.
    pub fn new(
        denominations: &Denominations,
        counts: &[u32],
        cap: CirculatingCap,
    ) -> Result<Self, ChipError> {
        if counts.len() != denominations.values().len() {
            return Err(ChipError::Template);
        }
        let value = counts.iter().zip(denominations.values()).try_fold(
            ChipAmount::ZERO,
            |total, (&count, &coin)| {
                total.checked_add(ChipAmount::new(coin)?.checked_mul(u64::from(count))?)
            },
        )?;
        cap.check(value)?;
        Ok(Self {
            denominations: denominations.clone(),
            counts: counts.to_vec(),
            value,
            cap,
        })
    }

    /// Exact sorted denominations represented by this inventory.
    #[must_use]
    pub const fn denominations(&self) -> &Denominations {
        &self.denominations
    }

    /// Exact counts; display glyph limits must not modify them.
    #[must_use]
    pub fn counts(&self) -> &[u32] {
        &self.counts
    }

    /// Remaining stack, equal to the weighted sum of counts.
    #[must_use]
    pub const fn value(&self) -> ChipAmount {
        self.value
    }

    /// Pays without mutating the source on success or rejection.
    /// # Errors
    /// Rejects mismatched solvers, unavailable selections, insufficient value or cap violations.
    pub fn pay(&self, payment: Payment<'_>, solver: &ChangeTable) -> Result<Self, ChipError> {
        self.transfer(payment, solver)
            .map(|(remaining, _)| remaining)
    }

    /// An empty bag with this inventory's denomination profile and cap.
    #[must_use]
    pub fn empty(&self) -> Self {
        Self {
            denominations: self.denominations.clone(),
            counts: vec![0; self.counts.len()],
            value: ChipAmount::ZERO,
            cap: self.cap,
        }
    }

    /// Combines actual chip counts without changing denominations or making change.
    /// # Errors
    /// Rejects different profiles or caps, count overflow, and excessive total value.
    pub fn merge(&self, other: &Self) -> Result<Self, ChipError> {
        if self.denominations != other.denominations || self.cap != other.cap {
            return Err(ChipError::InventoryMismatch);
        }
        self.add_chips(self.counts.clone(), other.counts.clone())
    }

    /// Checks new counts using this inventory's denomination profile and cap.
    pub(crate) fn with_counts(&self, counts: &[u32]) -> Result<Self, ChipError> {
        Self::new(&self.denominations, counts, self.cap)
    }

    /// Exchanges denominations at equal value without conserving bank counts.
    /// # Errors
    /// Rejects malformed counts, overflow, or any change in total value.
    pub fn exchange(&self, counts: &[u32]) -> Result<Self, ChipError> {
        let exchanged = self.with_counts(counts)?;
        if exchanged.value != self.value {
            return Err(ChipError::Template);
        }
        Ok(exchanged)
    }

    /// Adds the chips for this refund or award to the existing stack.
    /// # Errors
    /// Rejects overflow, cap violations or a mismatched solver.
    pub fn credit(&self, amount: ChipAmount, solver: &ChangeTable) -> Result<Self, ChipError> {
        if solver.denominations() != &self.denominations {
            return Err(ChipError::SolverMismatch);
        }
        let value = self.value.checked_add(amount)?;
        self.cap.check(value)?;
        solver.cap().check(value)?;
        self.add_chips(self.counts.clone(), solver.counts(amount)?)
    }

    fn add_chips(&self, mut counts: Vec<u32>, added: Vec<u32>) -> Result<Self, ChipError> {
        for (owned, added) in counts.iter_mut().zip(added) {
            *owned = owned.checked_add(added).ok_or(ChipError::CountOverflow)?;
        }
        Self::new(&self.denominations, &counts, self.cap)
    }
}

/// Pays a numeric-only stack without constructing or requiring an inventory.
/// # Errors
/// Rejects manual selections, insufficient funds or a stack above the cap.
pub fn pay_numeric(
    stack: ChipAmount,
    payment: Payment<'_>,
    cap: CirculatingCap,
) -> Result<ChipAmount, ChipError> {
    cap.check(stack)?;
    match payment {
        Payment::Automatic(debit) => stack
            .checked_sub(debit)
            .map_err(|_| ChipError::InsufficientValue),
        Payment::Manual { .. } => Err(ChipError::NumericSelection),
    }
}
