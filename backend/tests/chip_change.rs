//! Exact custom change checked against independent count-vector enumeration.

use openholdem_backend::engine::{
    chips::{ChangeTable, ChipError, CirculatingCap, Denominations},
    money::ChipAmount,
};
use proptest::prelude::*;

fn enumerate(values: &[u64], amount: u64) -> Result<Vec<u32>, ChipError> {
    match values.split_last() {
        None => Err(ChipError::Denominations),
        Some((&1, [])) => Ok(vec![
            u32::try_from(amount).map_err(|_| ChipError::CountOverflow)?,
        ]),
        Some((&largest, smaller)) => (0..=amount / largest)
            .map(|count| {
                let mut counts = enumerate(smaller, amount - count * largest)?;
                counts.push(u32::try_from(count).map_err(|_| ChipError::CountOverflow)?);
                Ok(counts)
            })
            .collect::<Result<Vec<_>, ChipError>>()?
            .into_iter()
            .min_by(|left, right| {
                left.iter()
                    .sum::<u32>()
                    .cmp(&right.iter().sum::<u32>())
                    .then_with(|| right.iter().rev().cmp(left.iter().rev()))
            })
            .ok_or(ChipError::SolverInvariant),
    }
}

#[test]
fn every_small_denomination_set_matches_count_vector_oracle() -> Result<(), ChipError> {
    for mask in 0u8..128 {
        let values: Vec<_> = std::iter::once(1)
            .chain((2u64..=8).filter(|coin| mask & (1 << (coin - 2)) != 0))
            .collect();
        let table = ChangeTable::custom(&Denominations::new(&values)?, CirculatingCap::new(35)?)?;
        for amount in 0..=35 {
            let expected = enumerate(&values, amount)?;

            let actual = table.counts(ChipAmount::new(amount)?)?;

            assert_eq!(
                actual, expected,
                "denominations={values:?}, amount={amount}"
            );
        }
    }
    Ok(())
}

#[test]
fn custom_counterexample_and_deterministic_tie_are_exact() -> Result<(), ChipError> {
    let counterexample =
        ChangeTable::custom(&Denominations::new(&[1, 3, 4])?, CirculatingCap::new(100)?)?;
    let tie = ChangeTable::custom(
        &Denominations::new(&[4, 1, 3, 2])?,
        CirculatingCap::new(100)?,
    )?;

    let results = [
        counterexample.counts(ChipAmount::new(6)?)?,
        tie.counts(ChipAmount::new(6)?)?,
    ];

    assert_eq!(results, [vec![0, 2, 0], vec![0, 1, 0, 1]]);
    Ok(())
}

#[test]
fn solver_handles_maximum_cap_and_rejects_larger_queries() -> Result<(), ChipError> {
    let cap = CirculatingCap::new(1_000_000)?;
    let table = ChangeTable::custom(&Denominations::new(&[1, 3, 4, 7, 11, 25, 99, 1000])?, cap)?;

    let result = table.counts(ChipAmount::new(1_000_000)?);

    assert_eq!(result?, vec![0, 0, 0, 0, 0, 0, 0, 1000]);
    assert_eq!(table.storage_bytes(), 4_000_004);
    assert_eq!(
        table.counts(ChipAmount::new(1_000_001)?),
        Err(ChipError::CirculatingLimit)
    );
    assert_eq!(table.counts(ChipAmount::ZERO)?, vec![0; 8]);
    Ok(())
}

#[test]
fn unit_only_solver_returns_all_million_chips() -> Result<(), ChipError> {
    let table = ChangeTable::custom(&Denominations::new(&[1])?, CirculatingCap::new(1_000_000)?)?;

    let result = table.counts(ChipAmount::new(1_000_000)?);

    assert_eq!(result?, vec![1_000_000]);
    Ok(())
}

proptest! {
    #[test]
    fn custom_change_matches_independent_brute_force(amount in 0u64..=35, other in prop::collection::btree_set(2u64..=12, 0..=4)) {
        let values: Vec<_> = std::iter::once(1).chain(other).collect();
        let table = ChangeTable::custom(&Denominations::new(&values)?, CirculatingCap::new(35)?)?;

        let counts = table.counts(ChipAmount::new(amount)?)?;

        prop_assert_eq!(&counts, &enumerate(&values, amount)?);
        prop_assert_eq!(counts.iter().zip(values).map(|(count,value)| u64::from(*count)*value).sum::<u64>(), amount);
    }

    #[test]
    fn automatic_greedy_matches_brute_force(amount in 0u64..=100, target in 1u64..=100_000) {
        let table = ChangeTable::automatic(target, CirculatingCap::new(100)?)?;

        let counts = table.counts(ChipAmount::new(amount)?)?;

        prop_assert_eq!(counts, enumerate(table.denominations().values(), amount)?);
        prop_assert_eq!(table.storage_bytes(), 0);
    }
}
