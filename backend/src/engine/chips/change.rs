//! Bounded minimum-chip change; custom tables contain one u32 per amount.

use super::{ChipError, CirculatingCap, Denominations};
use crate::engine::money::ChipAmount;

#[derive(Debug)]
enum Strategy {
    Greedy,
    Exact(Vec<u32>),
}

/// Immutable synchronous change solver. Build custom tables off runtime workers.
///
/// Tables are intentionally not cloneable; caches lend them instead of leaking
/// retained table handles past eviction. Maximum DP storage is 4,000,004 bytes.
#[derive(Debug)]
pub struct ChangeTable {
    denominations: Denominations,
    cap: CirculatingCap,
    strategy: Strategy,
}

impl ChangeTable {
    /// Creates a DP-free greedy solver for the canonical automatic chain.
    /// # Errors
    /// Rejects targets outside the buy-in bounds.
    pub fn automatic(target: u64, cap: CirculatingCap) -> Result<Self, ChipError> {
        Ok(Self {
            denominations: Denominations::automatic(target)?,
            cap,
            strategy: Strategy::Greedy,
        })
    }

    /// Builds exact minimum counts for every amount through the configured cap.
    /// The recurrence is min(1 + minimum[amount - coin]) over usable coins.
    /// # Errors
    /// Returns allocation or checked arithmetic failures without a partial table.
    pub fn custom(denominations: &Denominations, cap: CirculatingCap) -> Result<Self, ChipError> {
        let length = usize::try_from(cap.value())
            .map_err(|_| ChipError::CirculatingLimit)?
            .checked_add(1)
            .ok_or(ChipError::CirculatingLimit)?;
        let mut minimum = Vec::<u32>::new();
        minimum
            .try_reserve_exact(length)
            .map_err(|_| ChipError::Allocation)?;
        minimum.push(0);
        for amount in 1..=cap.value() {
            let mut best = u32::try_from(amount).map_err(|_| ChipError::CountOverflow)?;
            for coin in denominations
                .values()
                .iter()
                .copied()
                .take_while(|coin| *coin <= amount)
            {
                let prior =
                    usize::try_from(amount.checked_sub(coin).ok_or(ChipError::SolverInvariant)?)
                        .map_err(|_| ChipError::SolverInvariant)?;
                let candidate = minimum
                    .get(prior)
                    .ok_or(ChipError::SolverInvariant)?
                    .checked_add(1)
                    .ok_or(ChipError::CountOverflow)?;
                best = best.min(candidate);
            }
            minimum.push(best);
        }
        Ok(Self {
            denominations: denominations.clone(),
            cap,
            strategy: Strategy::Exact(minimum),
        })
    }

    /// Denominations corresponding to the returned ascending count vector.
    #[must_use]
    pub const fn denominations(&self) -> &Denominations {
        &self.denominations
    }

    /// Largest query supported by this table.
    #[must_use]
    pub const fn cap(&self) -> CirculatingCap {
        self.cap
    }

    /// Reserved DP backing bytes, excluding the bounded denomination key and metadata.
    #[must_use]
    pub const fn storage_bytes(&self) -> usize {
        match &self.strategy {
            Strategy::Greedy => 0,
            Strategy::Exact(minimum) => minimum.capacity() * size_of::<u32>(),
        }
    }

    /// Returns exact minimum counts; equal-count solutions prefer larger coins
    /// lexicographically. Choosing the largest optimal first coin recursively
    /// yields that order without storing a full count vector per DP cell.
    /// # Errors
    /// Rejects amounts above the table cap or internal arithmetic inconsistency.
    pub fn counts(&self, amount: ChipAmount) -> Result<Vec<u32>, ChipError> {
        self.cap.check(amount)?;
        let mut remaining = amount.value();
        let mut counts = vec![0u32; self.denominations.values().len()];
        match &self.strategy {
            Strategy::Greedy => {
                for (coin, count) in self.denominations.values().iter().zip(&mut counts).rev() {
                    *count =
                        u32::try_from(remaining / coin).map_err(|_| ChipError::CountOverflow)?;
                    remaining %= coin;
                }
            }
            Strategy::Exact(minimum) => {
                while remaining > 0 {
                    let current = *minimum
                        .get(usize::try_from(remaining).map_err(|_| ChipError::SolverInvariant)?)
                        .ok_or(ChipError::SolverInvariant)?;
                    let mut chosen = false;
                    for (coin, count) in self.denominations.values().iter().zip(&mut counts).rev() {
                        if let Some(rest) = remaining.checked_sub(*coin) {
                            let prior = *minimum
                                .get(
                                    usize::try_from(rest)
                                        .map_err(|_| ChipError::SolverInvariant)?,
                                )
                                .ok_or(ChipError::SolverInvariant)?;
                            if prior.checked_add(1) == Some(current) {
                                *count = count.checked_add(1).ok_or(ChipError::CountOverflow)?;
                                remaining = rest;
                                chosen = true;
                                break;
                            }
                        }
                    }
                    if !chosen {
                        return Err(ChipError::SolverInvariant);
                    }
                }
            }
        }
        Ok(counts)
    }
}
