use super::{SearchOutcome, plan};
use crate::engine::{
    chips::{ChipError, CirculatingCap, Denominations, Inventory},
    ids::PlayerId,
    money::ChipAmount,
    nlhe::settlement::SettlementError,
    settlement::Settlement,
};
use uuid::Uuid;

mod exhaustive;
mod slices;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn inventory(values: &[u64], counts: &[u32], cap: u64) -> TestResult<Inventory> {
    Ok(Inventory::new(
        &Denominations::new(values)?,
        counts,
        CirculatingCap::new(cap)?,
    )?)
}

fn settlements(entitlements: &[(u64, u64)]) -> TestResult<Vec<Settlement>> {
    entitlements
        .iter()
        .enumerate()
        .map(|(seat, &(award, refund))| {
            Ok(Settlement::new(
                PlayerId::from_uuid(Uuid::from_u128(u128::try_from(seat)? + 1)),
                ChipAmount::new(award + refund)?,
                ChipAmount::new(award)?,
            )
            .with_refund(ChipAmount::new(refund)?))
        })
        .collect()
}

#[test]
fn jointly_partitions_noncanonical_stock_without_exchanging_any_chips() -> TestResult {
    let stock = inventory(&[1, 2, 3], &[1, 2, 1], 100)?;
    let empty = stock.empty();
    let results = settlements(&[(4, 0), (3, 0), (1, 0)])?;
    let original = stock.clone();

    let outcome = plan(&[&stock, &empty, &empty], &results, 1000)?;

    assert_eq!(
        outcome,
        SearchOutcome::Found(vec![
            inventory(&[1, 2, 3], &[0, 2, 0], 100)?,
            inventory(&[1, 2, 3], &[0, 0, 1], 100)?,
            inventory(&[1, 2, 3], &[1, 0, 0], 100)?,
        ])
    );
    assert_eq!(stock, original);
    Ok(())
}

#[test]
fn backtracks_refund_subset_to_retain_both_refund_and_award_from_source() -> TestResult {
    let source = inventory(&[1, 2, 3], &[0, 1, 1], 100)?;
    let other = inventory(&[1, 2, 3], &[1, 1, 0], 100)?;
    let empty = source.empty();
    let results = settlements(&[(1, 2), (4, 0), (1, 0)])?;

    let outcome = plan(&[&source, &other, &empty], &results, 1000)?;

    assert_eq!(
        outcome,
        SearchOutcome::Found(vec![
            inventory(&[1, 2, 3], &[0, 0, 1], 100)?,
            inventory(&[1, 2, 3], &[0, 2, 0], 100)?,
            inventory(&[1, 2, 3], &[1, 0, 0], 100)?,
        ])
    );
    Ok(())
}

#[test]
fn refund_cannot_be_funded_from_another_source_even_when_pooled_targets_fit() -> TestResult {
    let source = inventory(&[1, 3], &[0, 1], 100)?;
    let other = inventory(&[1, 3], &[2, 0], 100)?;
    let cases = [
        (settlements(&[(0, 1), (4, 0)])?, SearchOutcome::Impossible),
        (
            settlements(&[(1, 0), (4, 0)])?,
            SearchOutcome::Found(vec![
                inventory(&[1, 3], &[1, 0], 100)?,
                inventory(&[1, 3], &[1, 1], 100)?,
            ]),
        ),
    ];

    for (results, expected) in cases {
        assert_eq!(plan(&[&source, &other], &results, 1000)?, expected);
    }
    Ok(())
}

#[test]
fn bounded_prefixes_are_deterministic_and_do_not_claim_impossibility() -> TestResult {
    let possible = inventory(&[1, 2, 3], &[1, 2, 1], 100)?;
    let impossible = inventory(&[1, 2, 3], &[0, 1, 2], 100)?;
    let empty = possible.empty();
    let cases = [
        (&possible, settlements(&[(4, 0), (3, 0), (1, 0)])?),
        (&impossible, settlements(&[(4, 0), (4, 0), (0, 0)])?),
    ];

    for (source, results) in cases {
        for budget in [0, 1] {
            for _ in 0..2 {
                assert_eq!(
                    plan(&[source, &empty, &empty], &results, budget)?,
                    SearchOutcome::Exhausted
                );
            }
        }
    }
    assert_eq!(
        plan(
            &[&impossible, &empty],
            &settlements(&[(4, 0), (4, 0)])?,
            1000
        )?,
        SearchOutcome::Impossible
    );
    Ok(())
}

#[test]
fn fills_unit_capacities_at_room_limits_without_per_unit_search() -> TestResult {
    let values = [1, 2, 3, 5, 7, 11, 13, ChipAmount::MAX.value()];
    let source = inventory(&values, &[1_000_000, 0, 0, 0, 0, 0, 0, 0], 1_000_000)?;
    let empty = source.empty();
    let mut sources = vec![&empty; 10];
    *sources.first_mut().ok_or("first source")? = &source;
    let results = settlements(&[
        (99_999, 1),
        (100_000, 0),
        (100_000, 0),
        (100_000, 0),
        (100_000, 0),
        (100_000, 0),
        (100_000, 0),
        (100_000, 0),
        (100_000, 0),
        (100_000, 0),
    ])?;

    let outcome = plan(&sources, &results, 100)?;

    assert_eq!(
        outcome,
        SearchOutcome::Found(vec![
            inventory(
                &values,
                &[100_000, 0, 0, 0, 0, 0, 0, 0],
                1_000_000
            )?;
            10
        ])
    );
    Ok(())
}

#[test]
fn rejects_malformed_inputs_before_interpreting_search_budget() -> TestResult {
    let source = inventory(&[1, 3], &[2, 1], 100)?;
    let empty = source.empty();
    let other_profile = inventory(&[1, 2], &[0, 0], 100)?;
    let other_cap = inventory(&[1, 3], &[0, 0], 99)?;
    let cases = [
        (
            vec![&source, &empty],
            settlements(&[(5, 0)])?,
            SettlementError::InvalidTerminal,
        ),
        (
            vec![&source, &empty],
            settlements(&[(4, 0), (0, 0)])?,
            SettlementError::InvalidTerminal,
        ),
        (
            vec![&source, &empty],
            settlements(&[(0, 6), (0, 0)])?,
            SettlementError::InvalidTerminal,
        ),
        (
            vec![&source, &source],
            settlements(&[(4, 1), (4, 1)])?,
            SettlementError::InvalidTerminal,
        ),
        (
            vec![&source, &other_profile],
            settlements(&[(5, 0), (0, 0)])?,
            ChipError::InventoryMismatch.into(),
        ),
        (
            vec![&source, &other_cap],
            settlements(&[(5, 0), (0, 0)])?,
            ChipError::InventoryMismatch.into(),
        ),
        (
            vec![&empty; 11],
            settlements(&[(0, 0); 11])?,
            SettlementError::InvalidTerminal,
        ),
    ];

    for (sources, results, expected) in cases {
        assert_eq!(plan(&sources, &results, 0), Err(expected));
    }
    Ok(())
}
