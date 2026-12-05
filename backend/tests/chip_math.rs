//! Required chip payment and malformed-input acceptance scenarios.

use openholdem_backend::engine::{
    chips::{
        BuyInBounds, ChangeTable, ChipConfig, ChipError, CirculatingCap, Denominations, Inventory,
        Payment, pay_numeric,
    },
    money::ChipAmount,
};

#[test]
fn custom_change_is_optimal_and_manual_change_conserves_value() -> Result<(), ChipError> {
    let denominations = Denominations::new(&[1, 3, 4])?;
    let cap = CirculatingCap::new(100)?;
    let table = ChangeTable::custom(&denominations, cap)?;
    let inventory = Inventory::new(&denominations, &[0, 0, 3], cap)?;

    let remaining = inventory.pay(
        Payment::Manual {
            debit: ChipAmount::new(2)?,
            counts: &[0, 0, 2],
        },
        &table,
    )?;

    assert_eq!(table.counts(ChipAmount::new(6)?)?, [0, 2, 0]);
    // Break one chip worth four to pay two and return two in change.
    assert_eq!(remaining.counts(), [2, 0, 2]);
    assert_eq!(remaining.value().value(), 10);
    assert_eq!(inventory.value().value(), 12);
    Ok(())
}

#[test]
fn malformed_templates_overflow_and_resource_exhaustion_are_rejected() -> Result<(), ChipError> {
    let cap = CirculatingCap::new(100)?;
    let denominations = Denominations::new(&[1, 3, 4])?;
    let bounds = BuyInBounds {
        small_blind: ChipAmount::new(1)?,
        big_blind: ChipAmount::new(2)?,
        minimum: ChipAmount::new(12)?,
        starting: ChipAmount::new(12)?,
        maximum: ChipAmount::new(12)?,
    };
    let invalid: &[&[(u64, u32)]] = &[
        &[(1, 0), (3, 1)],
        &[(1, 0), (1, 12)],
        &[(0, 12), (1, 0)],
        &[(3, 4)],
    ];

    let rejected = invalid
        .iter()
        .all(|template| ChipConfig::custom(bounds, template, cap).is_err());

    assert!(rejected);
    assert!(Inventory::new(&denominations, &[0, u32::MAX, 0], cap).is_err());
    assert!(
        Inventory::new(
            &Denominations::new(&[1, ChipAmount::MAX.value()])?,
            &[0, 2],
            cap
        )
        .is_err()
    );
    assert!(CirculatingCap::new(1_000_001).is_err());
    assert!(Inventory::new(&denominations, &[101, 0, 0], cap).is_err());
    assert!(Inventory::new(&denominations, &[1, 2], cap).is_err());
    assert_eq!(
        pay_numeric(
            ChipAmount::new(12)?,
            Payment::Manual {
                debit: ChipAmount::new(1)?,
                counts: &[]
            },
            cap
        ),
        Err(ChipError::NumericSelection)
    );
    Ok(())
}
