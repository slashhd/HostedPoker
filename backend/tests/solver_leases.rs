//! Resident ownership survives cache eviction without duplicating DP backing.

use openholdem_backend::engine::chips::{
    CirculatingCap, Denominations, SolverCache, SolverPoolError,
};

#[test]
fn evicted_live_key_reuses_resident_when_reacquired() -> Result<(), Box<dyn std::error::Error>> {
    let mut pool = SolverCache::new(CirculatingCap::new(200)?);
    let key = Denominations::new(&[1, 3, 4])?;
    let lease = pool.lease(&key)?;
    for coin in 5..=13 {
        pool.table(&Denominations::new(&[1, coin])?)?;
    }
    assert!(!pool.contains(&key));
    let builds = pool.build_count();

    let reused = pool.lease(&Denominations::new(&[4, 1, 3])?)?;

    assert_eq!(pool.build_count(), builds);
    assert_eq!(pool.resident_count(), 8);
    assert_eq!(pool.len(), 8);
    drop((lease, reused));
    Ok(())
}

#[test]
fn active_profiles_are_not_limited_to_cache_capacity() -> Result<(), Box<dyn std::error::Error>> {
    let mut pool = SolverCache::new(CirculatingCap::new(200)?);
    let mut leases = Vec::new();
    for coin in 2..=129 {
        leases.push(pool.lease(&Denominations::new(&[1, coin])?)?);
        assert!(pool.len() <= 8);
        assert!(pool.resident_count() <= 136);
        assert!(pool.indexed_count() <= 136);
        if coin == 10 {
            assert_eq!(pool.resident_count(), 9);
        }
    }
    assert_eq!(pool.resident_count(), 128);
    assert_eq!(pool.build_count().value(), 128);
    drop(leases);
    assert_eq!(pool.resident_count(), 8);
    Ok(())
}

#[test]
fn exhausted_budget_rejects_before_build_and_recovers_after_drop()
-> Result<(), Box<dyn std::error::Error>> {
    let mut pool = SolverCache::with_resident_limit(CirculatingCap::new(30)?, 1);
    let lease = pool.lease(&Denominations::new(&[1, 3, 4])?)?;

    let rejected = pool.lease(&Denominations::new(&[1, 2])?);

    assert!(matches!(rejected, Err(SolverPoolError::Busy)));
    assert_eq!(pool.build_count().value(), 1);
    assert_eq!(pool.resident_count(), 1);
    assert_eq!(pool.len(), 0);
    drop(lease);
    let _replacement = pool.lease(&Denominations::new(&[1, 2])?)?;
    assert_eq!(pool.build_count().value(), 2);
    Ok(())
}

#[test]
fn repeated_churn_prunes_dead_keys() -> Result<(), Box<dyn std::error::Error>> {
    let mut pool = SolverCache::new(CirculatingCap::new(30)?);
    for coin in 2..=1000 {
        let _lease = pool.lease(&Denominations::new(&[1, coin])?)?;
        assert!(pool.len() <= 8);
        assert!(pool.resident_count() <= 8);
        assert!(pool.indexed_count() <= 8);
    }
    Ok(())
}

#[test]
fn all_136_residents_are_accounted_and_the_next_build_is_busy()
-> Result<(), Box<dyn std::error::Error>> {
    let mut pool = SolverCache::new(CirculatingCap::new(20)?);
    let mut leases = Vec::new();
    for coin in 2..=137 {
        leases.push(pool.lease(&Denominations::new(&[1, coin])?)?);
    }

    let rejected = pool.lease(&Denominations::new(&[1, 138])?);

    assert!(matches!(rejected, Err(SolverPoolError::Busy)));
    assert_eq!(pool.build_count().value(), 136);
    assert_eq!(pool.resident_count(), 136);
    assert_eq!(pool.indexed_count(), 136);
    assert_eq!(leases.len(), 136);
    leases.remove(0);
    let _replacement = pool.lease(&Denominations::new(&[1, 138])?)?;
    assert_eq!(pool.resident_count(), 136);
    assert_eq!(pool.indexed_count(), 136);
    Ok(())
}

#[test]
fn evicted_canonical_key_reuses_resident_when_all_slots_are_owned()
-> Result<(), Box<dyn std::error::Error>> {
    let mut pool = SolverCache::with_resident_limit(CirculatingCap::new(20)?, 2);
    let first = pool.lease(&Denominations::new(&[1, 3, 4])?)?;
    let second = pool.lease(&Denominations::new(&[1, 2])?)?;
    assert!(matches!(
        pool.lease(&Denominations::new(&[1, 5])?),
        Err(SolverPoolError::Busy)
    ));
    assert!(!pool.contains(&Denominations::new(&[1, 3, 4])?));

    let reused = pool.lease(&Denominations::new(&[4, 1, 3])?)?;

    assert_eq!(pool.build_count().value(), 2);
    assert_eq!(pool.resident_count(), 2);
    assert_eq!(pool.indexed_count(), 2);
    drop((first, second, reused));
    Ok(())
}
