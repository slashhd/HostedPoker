//! Bounded cache reuse and eviction properties.

use openholdem_backend::engine::{
    chips::{ChipError, CirculatingCap, Denominations, SolverCache},
    money::ChipAmount,
};
use proptest::prelude::*;

#[test]
fn cache_reuses_sorted_keys_and_evicts_before_ninth_table() -> Result<(), Box<dyn std::error::Error>>
{
    let mut cache = SolverCache::new(CirculatingCap::new(100)?);
    let sorted = Denominations::new(&[1, 3, 4])?;
    let shuffled = Denominations::new(&[4, 1, 3])?;
    let first = std::ptr::from_ref(cache.table(&sorted)?);

    let second = std::ptr::from_ref(cache.table(&shuffled)?);

    assert_eq!(first, second);
    assert_eq!(cache.len(), 1);
    assert_eq!(cache.build_count().value(), 1);
    for coin in 5..=13 {
        let key = Denominations::new(&[1, coin])?;
        assert_eq!(cache.table(&key)?.counts(ChipAmount::new(coin)?)?, [0, 1]);
        assert!(cache.len() <= 8);
    }
    assert_eq!(cache.len(), 8);
    assert!(!cache.contains(&sorted));
    assert!(!cache.contains(&Denominations::new(&[1, 5])?));
    assert!(cache.contains(&Denominations::new(&[1, 6])?));
    assert_eq!(cache.build_count().value(), 10);
    assert_eq!(
        cache.table(&sorted)?.counts(ChipAmount::new(6)?)?,
        [0, 2, 0]
    );
    assert_eq!(cache.len(), 8);
    assert_eq!(cache.build_count().value(), 11);
    assert!(!cache.contains(&Denominations::new(&[1, 6])?));
    Ok(())
}

#[test]
fn full_capacity_cache_remains_bounded_at_million_unit_cap()
-> Result<(), Box<dyn std::error::Error>> {
    let mut cache = SolverCache::new(CirculatingCap::new(1_000_000)?);

    for coin in 2..=10 {
        let key = Denominations::new(&[1, coin])?;
        let table = cache.table(&key)?;
        let counts = table.counts(ChipAmount::new(1_000_000)?)?;

        assert_eq!(table.storage_bytes(), 4_000_004);
        assert_eq!(
            counts,
            [
                u32::try_from(1_000_000 % coin).map_err(|_| ChipError::CountOverflow)?,
                u32::try_from(1_000_000 / coin).map_err(|_| ChipError::CountOverflow)?
            ]
        );
        assert!(cache.len() <= 8);
    }
    assert_eq!(cache.len(), 8);
    Ok(())
}

proptest! {
    #[test]
    fn cache_churn_never_exceeds_eight_tables(coins in prop::collection::vec(2u64..=30, 1..=30)) {
        let mut cache = SolverCache::new(CirculatingCap::new(30)?);

        for coin in coins {
            let key = Denominations::new(&[coin, 1])?;
            let counts = cache.table(&key)?.counts(ChipAmount::new(coin)?)?;

            prop_assert_eq!(counts, [0, 1]);
            prop_assert!(cache.len() <= 8);
        }
    }
}
