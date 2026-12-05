//! Exact transfers retain owned denominations before making necessary change.

use openholdem_backend::engine::{
    chips::{
        BuyInBounds, ChangeTable, ChipConfig, CirculatingCap, Denominations, Inventory, Payment,
    },
    money::ChipAmount,
};
use proptest::prelude::*;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn bounded_selection_preserves_chips_when_canonical_and_greedy_miss() -> TestResult {
    let cap = CirculatingCap::new(100)?;
    let values = Denominations::new(&[1, 4, 6, 9])?;
    let solver = ChangeTable::custom(&values, cap)?;
    let inventory = Inventory::new(&values, &[0, 3, 0, 1], cap)?;

    let (remaining, paid) =
        inventory.transfer(Payment::Automatic(ChipAmount::new(12)?), &solver)?;

    assert_eq!(paid.counts(), [0, 3, 0, 0]);
    assert_eq!(remaining.counts(), [0, 0, 0, 1]);
    assert_eq!(remaining.merge(&paid)?, inventory);
    Ok(())
}

#[test]
fn manual_exact_selection_keeps_two_fives_and_breaks_only_when_needed() -> TestResult {
    let cap = CirculatingCap::new(100)?;
    let values = Denominations::new(&[1, 5, 10])?;
    let solver = ChangeTable::custom(&values, cap)?;
    let inventory = Inventory::new(&values, &[0, 2, 1], cap)?;
    for (debit, counts, remaining, paid) in [
        (10, [0, 2, 0], [0, 0, 1], [0, 2, 0]),
        (7, [0, 0, 1], [3, 2, 0], [2, 1, 0]),
    ] {
        let (actual_remaining, actual_paid) = inventory.transfer(
            Payment::Manual {
                debit: ChipAmount::new(debit)?,
                counts: &counts,
            },
            &solver,
        )?;
        assert_eq!(actual_remaining.counts(), remaining);
        assert_eq!(actual_paid.counts(), paid);
        assert_eq!(
            actual_remaining.value().checked_add(actual_paid.value())?,
            inventory.value()
        );
    }
    Ok(())
}

#[test]
fn automatic_buy_ins_share_room_profile_without_compacting_initial_distribution() -> TestResult {
    let config = ChipConfig::automatic(
        BuyInBounds {
            small_blind: ChipAmount::new(10)?,
            big_blind: ChipAmount::new(20)?,
            minimum: ChipAmount::new(1000)?,
            starting: ChipAmount::new(2000)?,
            maximum: ChipAmount::new(10000)?,
        },
        CirculatingCap::new(1_000_000)?,
    )?;

    let first = config.admit(ChipAmount::new(2000)?, ChipAmount::ZERO)?;
    let second = config.admit(ChipAmount::new(10000)?, first.value())?;

    assert_eq!(first.denominations(), second.denominations());
    assert_eq!(first.counts(), [20, 11, 1, 4, 3, 0]);
    assert_eq!(first.merge(&second)?.value().value(), 12000);
    Ok(())
}

proptest! {
    #[test]
    fn available_subsets_never_require_bank_change(
        other in prop::collection::btree_set(2u64..=20, 0..=7),
        owned in prop::collection::vec(0u32..=8, 8),
        selection in prop::collection::vec(0u32..=8, 8),
    ) {
        let values = Denominations::new(&std::iter::once(1).chain(other).collect::<Vec<_>>())?;
        let counts: Vec<_> = owned.into_iter().take(values.values().len()).collect();
        let selected: Vec<_> = counts.iter().zip(selection).map(|(&held, chosen)| held.min(chosen)).collect();
        let cap = CirculatingCap::new(2000)?;
        let solver = ChangeTable::custom(&values, cap)?;
        let source = Inventory::new(&values, &counts, cap)?;
        let debit = Inventory::new(&values, &selected, cap)?.value();

        let (remaining, paid) = source.transfer(Payment::Automatic(debit), &solver)?;

        prop_assert_eq!(paid.value(), debit);
        prop_assert_eq!(remaining.merge(&paid)?, source);
    }
}
