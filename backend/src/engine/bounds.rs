//! Game-neutral inclusive amount bounds; action meaning belongs to each game.

use super::{errors::EngineError, money::ChipAmount};

/// Exact inclusive interval for one game-specific amount action.
///
/// Discrete actions and exceptional amounts (such as a short all-in) belong in
/// the game's associated legal-action type, not inside an over-broad interval.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AmountBounds {
    minimum: ChipAmount,
    maximum: ChipAmount,
}

impl AmountBounds {
    /// Constructs an ordered interval without rounding.
    /// # Errors
    /// Returns [`EngineError::InvalidBounds`] when minimum exceeds maximum.
    pub fn new(minimum: ChipAmount, maximum: ChipAmount) -> Result<Self, EngineError> {
        if minimum > maximum {
            return Err(EngineError::InvalidBounds);
        }
        Ok(Self { minimum, maximum })
    }
    /// Inclusive lower endpoint.
    #[must_use]
    pub const fn minimum(self) -> ChipAmount {
        self.minimum
    }
    /// Inclusive upper endpoint.
    #[must_use]
    pub const fn maximum(self) -> ChipAmount {
        self.maximum
    }
    /// Whether the amount lies within both endpoints.
    #[must_use]
    pub fn contains(self, amount: ChipAmount) -> bool {
        self.minimum <= amount && amount <= self.maximum
    }
}
