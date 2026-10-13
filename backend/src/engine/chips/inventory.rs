//! Value-preserving virtual-bank payments and exchanges.

use super::{ChangeTable, ChipError, CirculatingCap, Denominations};
use crate::engine::money::ChipAmount;

/// An incremental debit, optionally paid with ascending denomination counts.
#[derive(Debug, Clone, Copy)]
pub enum Payment<'a> {
    /// Let the bank normalize the remaining value.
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
        if solver.denominations() != &self.denominations {
            return Err(ChipError::SolverMismatch);
        }
        match payment {
            Payment::Automatic(debit) => {
                let remaining = self
                    .value
                    .checked_sub(debit)
                    .map_err(|_| ChipError::InsufficientValue)?;
                Self::new(&self.denominations, &solver.counts(remaining)?, self.cap)
            }
            Payment::Manual { debit, counts } => {
                if counts.len() != self.counts.len()
                    || counts
                        .iter()
                        .zip(&self.counts)
                        .any(|(selected, owned)| selected > owned)
                {
                    return Err(ChipError::Selection);
                }
                let selected = Self::new(&self.denominations, counts, self.cap)?;
                let refund = selected
                    .value
                    .checked_sub(debit)
                    .map_err(|_| ChipError::InsufficientValue)?;
                let change = solver.counts(refund)?;
                let remaining: Result<Vec<_>, _> = self
                    .counts
                    .iter()
                    .zip(counts)
                    .zip(change)
                    .map(|((&owned, &selected), returned)| {
                        owned
                            .checked_sub(selected)
                            .and_then(|count| count.checked_add(returned))
                            .ok_or(ChipError::CountOverflow)
                    })
                    .collect();
                Self::new(&self.denominations, &remaining?, self.cap)
            }
        }
    }

    /// Exchanges denominations at equal value without conserving bank counts.
    /// # Errors
    /// Rejects malformed counts, overflow, or any change in total value.
    pub fn exchange(&self, counts: &[u32]) -> Result<Self, ChipError> {
        let exchanged = Self::new(&self.denominations, counts, self.cap)?;
        if exchanged.value != self.value {
            return Err(ChipError::Template);
        }
        Ok(exchanged)
    }

    /// Credits a numeric refund or award and normalizes the resulting stack.
    /// # Errors
    /// Rejects overflow, cap violations or a mismatched solver.
    pub fn credit(&self, amount: ChipAmount, solver: &ChangeTable) -> Result<Self, ChipError> {
        if solver.denominations() != &self.denominations {
            return Err(ChipError::SolverMismatch);
        }
        let value = self.value.checked_add(amount)?;
        self.cap.check(value)?;
        Self::new(&self.denominations, &solver.counts(value)?, self.cap)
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
