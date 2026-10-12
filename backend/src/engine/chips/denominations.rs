//! Validated denomination keys and explicit solver resource budgets.

use super::ChipError;
use crate::engine::{
    money::ChipAmount,
    types::{DenominationCount, MAX_BUY_IN, MAX_ROOM_CIRCULATING_VALUE},
};

/// Sorted, unique positive denominations including one; never more than eight.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Denominations(Vec<u64>);

impl Denominations {
    /// Parses a bounded denomination set without silently deduplicating it.
    /// # Errors
    /// Rejects empty, duplicate, zero, missing-unit or oversized sets/amounts.
    pub fn new(values: &[u64]) -> Result<Self, ChipError> {
        if values.is_empty()
            || values.len()
                > usize::try_from(DenominationCount::MAX).map_err(|_| ChipError::Denominations)?
        {
            return Err(ChipError::Denominations);
        }
        let mut sorted = values.to_vec();
        sorted.sort_unstable();
        if sorted.first() != Some(&1) || sorted.windows(2).any(|pair| pair.first() == pair.last()) {
            return Err(ChipError::Denominations);
        }
        for value in &sorted {
            ChipAmount::new(*value)?;
        }
        Ok(Self(sorted))
    }

    /// Builds the canonical divisibility chain for the selected starting stack.
    /// # Errors
    /// Rejects zero or a target above the buy-in safety cap.
    pub fn automatic(target: u64) -> Result<Self, ChipError> {
        if target == 0 || target > MAX_BUY_IN {
            return Err(ChipError::BuyIn);
        }
        let cutoff = (target / 4).max(1);
        Ok(Self(
            [1, 5, 25, 100, 500, 1000, 5000, 25000]
                .into_iter()
                .take_while(|value| *value <= cutoff)
                .collect(),
        ))
    }

    /// Borrows the ascending denomination values.
    #[must_use]
    pub fn values(&self) -> &[u64] {
        &self.0
    }
}

/// Nonzero room circulating-value ceiling, bounded independently of storage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CirculatingCap(u64);

impl CirculatingCap {
    /// Parses the allocation/value budget before any table is allocated.
    /// # Errors
    /// Rejects zero or values above the global circulating safety ceiling.
    pub const fn new(value: u64) -> Result<Self, ChipError> {
        if value == 0 || value > MAX_ROOM_CIRCULATING_VALUE {
            Err(ChipError::CirculatingLimit)
        } else {
            Ok(Self(value))
        }
    }

    /// Returns the exact configured ceiling.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }

    /// Checks an amount against this room's resource budget.
    /// # Errors
    /// Rejects amounts larger than the configured cap.
    pub const fn check(self, amount: ChipAmount) -> Result<(), ChipError> {
        if amount.value() > self.0 {
            Err(ChipError::CirculatingLimit)
        } else {
            Ok(())
        }
    }
}
