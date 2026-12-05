//! Inventory rejection and conservation properties.

use openholdem_backend::engine::{
    chips::{
        ChangeTable, ChipError, CirculatingCap, Denominations, Inventory, Payment, pay_numeric,
    },
    money::ChipAmount,
};
use proptest::prelude::*;

#[test]
fn automatic_debits_preserve_unspent_chips_and_break_at_most_one() -> Result<(), ChipError> {
    let cap = CirculatingCap::new(4000)?;
    let values = Denominations::new(&[1, 4, 6, 9, 20, 50])?;
    let table = ChangeTable::custom(&values, cap)?;
    let cases = [
        ([10, 10, 10, 10, 10, 10], 12, [10, 10, 8, 10, 10, 10]),
        ([0, 3, 0, 1, 1, 1], 12, [0, 0, 0, 1, 1, 1]),
        ([0, 0, 0, 0, 2, 2], 3, [0, 2, 0, 1, 1, 2]),
        ([0, 3, 0, 0, 1, 1], 8, [0, 1, 0, 0, 1, 1]),
        ([0, 3, 0, 1, 1, 1], 0, [0, 3, 0, 1, 1, 1]),
        ([0, 3, 0, 1, 1, 1], 91, [0, 0, 0, 0, 0, 0]),
    ];
    for (owned, debit, expected) in cases {
        let inventory = Inventory::new(&values, &owned, cap)?;
        let debit = ChipAmount::new(debit)?;

        let paid = inventory.pay(Payment::Automatic(debit), &table)?;

        assert_eq!(paid.counts(), expected, "owned {owned:?}, debit {debit}");
        assert_eq!(paid.value().checked_add(debit)?, inventory.value());
        assert_eq!(paid.denominations(), &values);
        assert_eq!(inventory.counts(), owned);
    }
    Ok(())
}

#[test]
fn credits_add_only_new_chips_repeatedly_without_compacting_holdings() -> Result<(), ChipError> {
    let cap = CirculatingCap::new(4000)?;
    let values = Denominations::new(&[1, 4, 6, 9, 20, 50])?;
    let table = ChangeTable::custom(&values, cap)?;
    let inventory = Inventory::new(&values, &[0, 3, 0, 1, 1, 1], cap)?;
    assert_eq!(inventory.credit(ChipAmount::ZERO, &table)?, inventory);
    let mut credited = inventory.clone();

    for count in 1..=3 {
        credited = credited.credit(ChipAmount::new(12)?, &table)?;

        assert_eq!(credited.counts(), [0, 3, 2 * count, 1, 1, 1]);
        assert_eq!(credited.value().value(), 91 + 12 * u64::from(count));
        assert_eq!(credited.denominations(), &values);
    }
    assert_eq!(inventory.counts(), [0, 3, 0, 1, 1, 1]);
    Ok(())
}

#[test]
fn manual_debits_remove_only_selections_and_add_only_overpayment_change() -> Result<(), ChipError> {
    let cap = CirculatingCap::new(4000)?;
    let values = Denominations::new(&[1, 4, 6, 9, 20, 50])?;
    let table = ChangeTable::custom(&values, cap)?;
    let inventory = Inventory::new(&values, &[0, 3, 0, 1, 1, 1], cap)?;
    for (debit, expected) in [(8, [0, 1, 0, 1, 1, 1]), (5, [3, 1, 0, 1, 1, 1])] {
        let debit = ChipAmount::new(debit)?;

        let paid = inventory.pay(
            Payment::Manual {
                debit,
                counts: &[0, 2, 0, 0, 0, 0],
            },
            &table,
        )?;

        assert_eq!(paid.counts(), expected);
        assert_eq!(paid.value().checked_add(debit)?, inventory.value());
    }
    Ok(())
}

#[test]
fn rejected_payments_preserve_the_original_inventory() -> Result<(), ChipError> {
    let cap = CirculatingCap::new(100)?;
    let values = Denominations::new(&[1, 3, 4])?;
    let table = ChangeTable::custom(&values, cap)?;
    let inventory = Inventory::new(&values, &[0, 0, 3], cap)?;
    let original = inventory.clone();
    let attempts = [
        Payment::Manual {
            debit: ChipAmount::new(1)?,
            counts: &[1, 0, 0],
        },
        Payment::Manual {
            debit: ChipAmount::new(5)?,
            counts: &[0, 0, 1],
        },
        Payment::Manual {
            debit: ChipAmount::new(1)?,
            counts: &[1],
        },
        Payment::Automatic(ChipAmount::new(13)?),
    ];

    let results: Vec<_> = attempts
        .into_iter()
        .map(|payment| inventory.pay(payment, &table))
        .collect();

    assert_eq!(
        results,
        [
            Err(ChipError::Selection),
            Err(ChipError::InsufficientValue),
            Err(ChipError::Selection),
            Err(ChipError::InsufficientValue)
        ]
    );
    assert_eq!(inventory, original);
    Ok(())
}

#[test]
fn bank_exchange_and_refund_preserve_exact_value() -> Result<(), ChipError> {
    let cap = CirculatingCap::new(100)?;
    let values = Denominations::new(&[1, 3, 4])?;
    let table = ChangeTable::custom(&values, cap)?;
    let inventory = Inventory::new(&values, &[0, 0, 3], cap)?;

    let exchanged = inventory.exchange(&[0, 4, 0])?;

    assert_eq!(exchanged.value(), inventory.value());
    assert_eq!(exchanged.counts(), [0, 4, 0]);
    assert_eq!(inventory.exchange(&[0, 3, 0]), Err(ChipError::Template));
    assert_eq!(
        exchanged
            .credit(ChipAmount::new(2)?, &table)?
            .value()
            .value(),
        14
    );
    assert!(exchanged.credit(ChipAmount::new(89)?, &table).is_err());
    let wrong = ChangeTable::custom(&Denominations::new(&[1, 2])?, cap)?;
    assert_eq!(
        inventory.pay(Payment::Automatic(ChipAmount::new(1)?), &wrong),
        Err(ChipError::SolverMismatch)
    );
    assert_eq!(
        inventory.credit(ChipAmount::new(1)?, &wrong),
        Err(ChipError::SolverMismatch)
    );
    Ok(())
}

proptest! {
    #[test]
    fn manual_payment_and_numeric_debit_have_identical_remaining_value(
        other in prop::collection::btree_set(2u64..=20, 0..=7),
        owned in prop::collection::vec(0u32..=20, 8),
        selected in prop::collection::vec(0u32..=20, 8),
        requested in 0u64..=1000,
    ) {
        let values = Denominations::new(&std::iter::once(1).chain(other).collect::<Vec<_>>())?;
        let counts: Vec<_> = owned.into_iter().take(values.values().len()).collect();
        let selection: Vec<_> = selected.iter().zip(&counts).map(|(chosen, held)| (*chosen).min(*held)).collect();
        let selected_value = selection.iter().zip(values.values()).map(|(&count, &value)| u64::from(count)*value).sum::<u64>();
        let debit = ChipAmount::new(requested.min(selected_value))?;
        let cap = CirculatingCap::new(4000)?;
        let table = ChangeTable::custom(&values, cap)?;
        let inventory = Inventory::new(&values, &counts, cap)?;

        let remaining = inventory.pay(Payment::Manual { debit, counts: &selection }, &table)?;

        prop_assert_eq!(remaining.value().checked_add(debit)?, inventory.value());
        prop_assert_eq!(remaining.value(), pay_numeric(inventory.value(), Payment::Automatic(debit), cap)?);
        prop_assert_eq!(remaining.value(), inventory.pay(Payment::Automatic(debit), &table)?.value());
        prop_assert_eq!(remaining.credit(debit, &table)?.value(), inventory.value());
        for ((&before, &sent), &after) in counts.iter().zip(&selection).zip(remaining.counts()) {
            prop_assert!(after >= before - sent);
        }
    }
}
