//! Inclusive exact-amount bounds for game-specific legal action descriptions.

use openholdem_backend::engine::{bounds::AmountBounds, errors::EngineError, money::ChipAmount};
use proptest::prelude::*;

#[test]
fn reversed_bounds_are_rejected() -> Result<(), EngineError> {
    let minimum = ChipAmount::new(2)?;

    let result = AmountBounds::new(minimum, ChipAmount::ZERO);

    assert_eq!(result, Err(EngineError::InvalidBounds));
    Ok(())
}

proptest! {
    #[test]
    fn inclusive_bounds_match_exact_integer_order(first in 0_u64..=1_000_000, second in 0_u64..=1_000_000, candidate in 0_u64..=1_000_000) {
        let minimum = first.min(second);
        let maximum = first.max(second);
        let bounds = AmountBounds::new(ChipAmount::new(minimum)?, ChipAmount::new(maximum)?)?;

        let contained = bounds.contains(ChipAmount::new(candidate)?);

        prop_assert_eq!(contained, (minimum..=maximum).contains(&candidate));
        prop_assert!(bounds.contains(bounds.minimum()));
        prop_assert!(bounds.contains(bounds.maximum()));
    }
}
