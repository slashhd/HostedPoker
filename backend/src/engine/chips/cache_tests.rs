use super::*;

#[test]
fn residency_is_reserved_before_builder_and_released_on_build_failure()
-> Result<(), SolverPoolError> {
    let mut pool = SolverCache::with_resident_limit(CirculatingCap::new(20)?, 1);
    let live = Arc::clone(&pool.live);
    let key = Denominations::new(&[1, 3, 4])?;

    let failed = pool.prepare_with(&key, |_, _| {
        assert_eq!(live.load(Ordering::SeqCst), 1);
        Err(ChipError::Allocation)
    });

    assert!(matches!(
        failed,
        Err(SolverPoolError::Chip(ChipError::Allocation))
    ));
    assert_eq!(pool.resident_count(), 0);
    assert_eq!(pool.build_count().value(), 0);
    assert_eq!(pool.indexed_count(), 0);
    let _lease = pool.lease(&key)?;
    assert_eq!(pool.resident_count(), 1);
    Ok(())
}

#[test]
fn budget_failure_never_invokes_builder() -> Result<(), SolverPoolError> {
    let mut pool = SolverCache::with_resident_limit(CirculatingCap::new(20)?, 0);

    let rejected = pool.prepare_with(&Denominations::new(&[1, 2])?, |_, _| {
        unreachable!("builder must not run without residency")
    });

    assert!(matches!(rejected, Err(SolverPoolError::Busy)));
    assert_eq!(pool.resident_count(), 0);
    Ok(())
}

#[test]
fn cloned_lease_outlives_pool_and_keeps_identical_backing() -> Result<(), SolverPoolError> {
    let mut pool = SolverCache::new(CirculatingCap::new(20)?);
    let lease = pool.lease(&Denominations::new(&[1, 3, 4])?)?;
    let copy = lease.clone();
    let live = Arc::clone(&pool.live);

    drop(pool);

    assert!(std::ptr::eq(lease.table(), copy.table()));
    assert_eq!(
        copy.table()
            .counts(crate::engine::money::ChipAmount::new(6).map_err(ChipError::from)?)?,
        [0, 2, 0]
    );
    drop(lease);
    assert_eq!(live.load(Ordering::SeqCst), 1);
    drop(copy);
    assert_eq!(live.load(Ordering::SeqCst), 0);
    Ok(())
}

#[test]
fn live_evicted_lease_reuses_exact_table_address() -> Result<(), SolverPoolError> {
    let mut pool = SolverCache::new(CirculatingCap::new(20)?);
    let key = Denominations::new(&[1, 3, 4])?;
    let lease = pool.lease(&key)?;
    for coin in 5..=13 {
        pool.table(&Denominations::new(&[1, coin])?)?;
    }

    let reused = pool.lease(&key)?;

    assert!(std::ptr::eq(lease.table(), reused.table()));
    assert_eq!(pool.build_count().value(), 10);
    Ok(())
}

#[test]
fn cached_key_skips_builder_when_residency_is_full() -> Result<(), SolverPoolError> {
    let mut pool = SolverCache::with_resident_limit(CirculatingCap::new(20)?, 1);
    let key = Denominations::new(&[1, 3, 4])?;
    let lease = pool.lease(&key)?;

    let index = pool.prepare_with(&key, |_, _| {
        unreachable!("same-key hit must not allocate another table")
    })?;

    assert!(std::ptr::eq(
        lease.table(),
        std::ptr::from_ref(
            &pool
                .tables
                .get(index)
                .ok_or(ChipError::SolverInvariant)?
                .table
        )
    ));
    assert_eq!(pool.resident_count(), 1);
    assert_eq!(pool.build_count().value(), 1);
    Ok(())
}

#[test]
fn last_building_slot_counts_toward_the_136_resident_budget() -> Result<(), SolverPoolError> {
    let mut pool = SolverCache::new(CirculatingCap::new(20)?);
    let mut leases = Vec::new();
    for coin in 2..=136 {
        leases.push(pool.lease(&Denominations::new(&[1, coin])?)?);
    }
    let live = Arc::clone(&pool.live);
    let key = Denominations::new(&[1, 137])?;

    pool.prepare_with(&key, |denominations, cap| {
        assert_eq!(live.load(Ordering::SeqCst), 136);
        assert!(matches!(
            ResidentPermit::acquire(&live, 136),
            Err(SolverPoolError::Busy)
        ));
        ChangeTable::custom(denominations, cap)
    })?;

    assert_eq!(pool.resident_count(), 136);
    assert_eq!(pool.build_count().value(), 136);
    assert_eq!(pool.len(), 8);
    assert_eq!(pool.indexed_count(), 136);
    assert_eq!(leases.len(), 135);
    Ok(())
}
