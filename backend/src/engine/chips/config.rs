//! Validated chip settings and exact initial distributions.

use super::{ChangeTable, ChipError, CirculatingCap, Denominations, Inventory};
use crate::engine::{money::ChipAmount, types::MAX_BUY_IN};

/// Chip-related room settings submitted for validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuyInBounds {
    /// Forced small blind.
    pub small_blind: ChipAmount,
    /// Forced big blind.
    pub big_blind: ChipAmount,
    /// Minimum selectable automatic buy-in.
    pub minimum: ChipAmount,
    /// Default stack and custom fixed buy-in.
    pub starting: ChipAmount,
    /// Maximum selectable automatic buy-in.
    pub maximum: ChipAmount,
}

impl BuyInBounds {
    fn validate(self, cap: CirculatingCap) -> Result<(), ChipError> {
        if self.small_blind == ChipAmount::ZERO
            || self.small_blind >= self.big_blind
            || self.big_blind > self.minimum
            || self.minimum > self.starting
            || self.starting > self.maximum
            || self.maximum.value() > MAX_BUY_IN
        {
            return Err(ChipError::Settings);
        }
        cap.check(self.maximum)
    }
}

#[derive(Debug, Clone)]
enum Distribution {
    Automatic,
    Custom(Inventory),
}

/// Validated chip configuration, independent of visual/numeric presentation.
#[derive(Debug, Clone)]
pub struct ChipConfig {
    bounds: BuyInBounds,
    cap: CirculatingCap,
    distribution: Distribution,
}

impl ChipConfig {
    /// Validates an automatic buy-in interval and blinds.
    /// # Errors
    /// Rejects unordered settings or values exceeding safety limits.
    pub fn automatic(bounds: BuyInBounds, cap: CirculatingCap) -> Result<Self, ChipError> {
        bounds.validate(cap)?;
        Ok(Self {
            bounds,
            cap,
            distribution: Distribution::Automatic,
        })
    }

    /// Fixes buy-in bounds to the starting stack and preserves denomination/count pairs.
    /// # Errors
    /// Rejects malformed denominations, settings, overflow or a template sum different from the buy-in.
    pub fn custom(
        bounds: BuyInBounds,
        template: &[(u64, u32)],
        cap: CirculatingCap,
    ) -> Result<Self, ChipError> {
        let bounds = BuyInBounds {
            minimum: bounds.starting,
            maximum: bounds.starting,
            ..bounds
        };
        bounds.validate(cap)?;
        if template.len() > 8 {
            return Err(ChipError::Denominations);
        }
        let denominations =
            Denominations::new(&template.iter().map(|&(value, _)| value).collect::<Vec<_>>())?;
        let mut pairs = template.to_vec();
        pairs.sort_unstable_by_key(|&(value, _)| value);
        let counts: Vec<_> = pairs.iter().map(|&(_, count)| count).collect();
        let inventory = Inventory::new(&denominations, &counts, cap)?;
        if inventory.value() != bounds.starting {
            return Err(ChipError::Template);
        }
        Ok(Self {
            bounds,
            cap,
            distribution: Distribution::Custom(inventory),
        })
    }

    /// Effective bounds, including fixed custom buy-in normalization.
    #[must_use]
    pub const fn bounds(&self) -> BuyInBounds {
        self.bounds
    }

    /// Validates a grant against both buy-in and current room circulation.
    /// Numeric-only admission can use this without requiring an inventory.
    /// # Errors
    /// Rejects buy-in interval or resulting room-cap violations.
    pub fn validate_admission(
        &self,
        buy_in: ChipAmount,
        circulating: ChipAmount,
    ) -> Result<(), ChipError> {
        if buy_in < self.bounds.minimum || buy_in > self.bounds.maximum {
            return Err(ChipError::BuyIn);
        }
        self.cap.check(circulating.checked_add(buy_in)?)
    }

    /// Builds the exact initial inventory for an admitted buy-in.
    /// # Errors
    /// Rejects invalid admission or checked count/value arithmetic failures.
    pub fn admit(
        &self,
        buy_in: ChipAmount,
        circulating: ChipAmount,
    ) -> Result<Inventory, ChipError> {
        self.admit_with_solver(buy_in, circulating)
            .map(|(inventory, _)| inventory)
    }

    pub(crate) fn admit_with_solver(
        &self,
        buy_in: ChipAmount,
        circulating: ChipAmount,
    ) -> Result<(Inventory, Option<ChangeTable>), ChipError> {
        self.validate_admission(buy_in, circulating)?;
        match &self.distribution {
            Distribution::Custom(inventory) => Ok((inventory.clone(), None)),
            Distribution::Automatic => {
                let initial_solver = ChangeTable::automatic(buy_in.value(), self.cap)?;
                let solver = ChangeTable::automatic(self.bounds.maximum.value(), self.cap)?;
                let mut remaining = buy_in.value();
                let mut counts = Vec::with_capacity(solver.denominations().values().len());
                for &value in initial_solver.denominations().values() {
                    let reserve = if value == 1 {
                        20
                    } else if value <= self.bounds.big_blind.value() {
                        10
                    } else {
                        0
                    };
                    let count = (remaining / value).min(reserve);
                    remaining = remaining
                        .checked_sub(value.checked_mul(count).ok_or(ChipError::CountOverflow)?)
                        .ok_or(ChipError::CountOverflow)?;
                    counts.push(u32::try_from(count).map_err(|_| ChipError::CountOverflow)?);
                }
                for (count, extra) in counts
                    .iter_mut()
                    .zip(initial_solver.counts(ChipAmount::new(remaining)?)?)
                {
                    *count = count.checked_add(extra).ok_or(ChipError::CountOverflow)?;
                }
                counts.resize(solver.denominations().values().len(), 0);
                let inventory = Inventory::new(solver.denominations(), &counts, self.cap)?;
                Ok((inventory, Some(solver)))
            }
        }
    }
}
