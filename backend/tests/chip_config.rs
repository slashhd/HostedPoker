//! Playable automatic and exact custom admission contracts.

use openholdem_backend::engine::{
    chips::{BuyInBounds, ChipConfig, ChipError, CirculatingCap},
    money::ChipAmount,
};
use proptest::prelude::*;

fn bounds() -> Result<BuyInBounds, ChipError> {
    Ok(BuyInBounds {
        small_blind: ChipAmount::new(10)?,
        big_blind: ChipAmount::new(20)?,
        minimum: ChipAmount::new(1000)?,
        starting: ChipAmount::new(2000)?,
        maximum: ChipAmount::new(10000)?,
    })
}

#[test]
fn automatic_admission_reserves_small_chips_before_greedy_remainder() -> Result<(), ChipError> {
    let config = ChipConfig::automatic(bounds()?, CirculatingCap::new(1_000_000)?)?;

    let inventory = config.admit(ChipAmount::new(2000)?, ChipAmount::ZERO)?;

    assert_eq!(
        inventory.denominations().values(),
        [1, 5, 25, 100, 500, 1000]
    );
    assert_eq!(inventory.counts(), [20, 11, 1, 4, 3, 0]);
    assert_eq!(inventory.value().value(), 2000);
    assert!(
        config
            .admit(ChipAmount::new(999)?, ChipAmount::ZERO)
            .is_err()
    );
    assert!(
        config
            .admit(ChipAmount::new(2000)?, ChipAmount::new(999_000)?)
            .is_err()
    );
    Ok(())
}

#[test]
fn custom_admission_preserves_paired_counts_and_forces_fixed_buy_in() -> Result<(), ChipError> {
    let config = ChipConfig::custom(
        bounds()?,
        &[(100, 19), (1, 0), (25, 4)],
        CirculatingCap::new(1_000_000)?,
    )?;

    let inventory = config.admit(ChipAmount::new(2000)?, ChipAmount::ZERO)?;

    assert_eq!(inventory.denominations().values(), [1, 25, 100]);
    assert_eq!(inventory.counts(), [0, 4, 19]);
    assert_eq!(config.bounds().minimum.value(), 2000);
    assert_eq!(config.bounds().maximum.value(), 2000);
    assert!(
        config
            .admit(ChipAmount::new(1000)?, ChipAmount::ZERO)
            .is_err()
    );
    Ok(())
}

#[test]
fn invalid_ordered_settings_and_buy_in_caps_are_rejected() -> Result<(), ChipError> {
    let base = bounds()?;
    let cap = CirculatingCap::new(1_000_000)?;
    let invalid = [
        BuyInBounds {
            small_blind: ChipAmount::ZERO,
            ..base
        },
        BuyInBounds {
            small_blind: base.big_blind,
            ..base
        },
        BuyInBounds {
            big_blind: ChipAmount::new(1001)?,
            ..base
        },
        BuyInBounds {
            minimum: ChipAmount::new(2001)?,
            ..base
        },
        BuyInBounds {
            maximum: ChipAmount::new(1999)?,
            ..base
        },
        BuyInBounds {
            maximum: ChipAmount::new(100_001)?,
            ..base
        },
    ];

    let rejected = invalid
        .into_iter()
        .all(|input| ChipConfig::automatic(input, cap).is_err());

    assert!(rejected);
    assert!(ChipConfig::automatic(base, CirculatingCap::new(1999)?).is_err());
    Ok(())
}

proptest! {
    #[test]
    fn admission_rejects_crossing_the_configured_room_cap(
        target in 2u64..=100_000,
        room_cap in 100_000u64..=1_000_000,
    ) {
        let bounds = BuyInBounds {
            small_blind: ChipAmount::new(1)?, big_blind: ChipAmount::new(2)?,
            minimum: ChipAmount::new(target)?, starting: ChipAmount::new(target)?, maximum: ChipAmount::new(target)?,
        };
        let config = ChipConfig::automatic(bounds, CirculatingCap::new(room_cap)?)?;
        let circulating = ChipAmount::new(room_cap - target + 1)?;

        let result = config.admit(ChipAmount::new(target)?, circulating);

        prop_assert_eq!(result, Err(ChipError::CirculatingLimit));
    }

    #[test]
    fn arbitrary_resource_caps_above_the_limit_are_rejected(cap in 1_000_001u64..=u64::MAX) {
        let result = CirculatingCap::new(cap);

        prop_assert_eq!(result, Err(ChipError::CirculatingLimit));
    }

    #[test]
    fn automatic_inventory_conserves_every_selected_buy_in(target in 2u64..=100_000, blind in 2u64..=100_000) {
        let big_blind = blind.min(target);
        let bounds = BuyInBounds { small_blind: ChipAmount::new(1)?, big_blind: ChipAmount::new(big_blind)?, minimum: ChipAmount::new(target)?, starting: ChipAmount::new(target)?, maximum: ChipAmount::new(target)? };
        let config = ChipConfig::automatic(bounds, CirculatingCap::new(1_000_000)?)?;

        let inventory = config.admit(ChipAmount::new(target)?, ChipAmount::ZERO)?;

        prop_assert_eq!(inventory.value().value(), target);
        let mut budget = target;
        for (&value, &count) in inventory.denominations().values().iter().zip(inventory.counts()) {
            if value <= big_blind {
                let reserved = (budget / value).min(if value == 1 {20} else {10});
                prop_assert!(u64::from(count) >= reserved);
                budget -= reserved * value;
            }
        }
    }
}
