//! Chip-specific limits remain separate from the storage amount domain.

use openholdem_backend::engine::{
    chips::{ChipError, CirculatingCap, Denominations},
    money::ChipAmount,
};

#[test]
fn denominations_reject_malformed_sets_before_allocating() -> Result<(), ChipError> {
    let inputs: &[&[u64]] = &[&[], &[0, 1], &[1, 1], &[3, 4], &[1, 2, 3, 4, 5, 6, 7, 8, 9]];

    let results: Vec<_> = inputs
        .iter()
        .map(|values| Denominations::new(values))
        .collect();

    assert!(results.iter().all(Result::is_err));
    assert_eq!(Denominations::new(&[4, 1, 3])?.values(), &[1, 3, 4]);
    assert!(Denominations::new(&[1, u64::MAX]).is_err());
    Ok(())
}

#[test]
fn circulating_cap_rejects_resource_exhaustion_without_shrinking_money() -> Result<(), ChipError> {
    let inputs = [0, 1, 1_000_000, 1_000_001, u64::MAX];

    let results = inputs.map(CirculatingCap::new);

    assert_eq!(
        results.map(|result| result.is_ok()),
        [false, true, true, false, false]
    );
    assert!(ChipAmount::new(1_000_001).is_ok());
    assert_eq!(
        CirculatingCap::new(100)?.check(ChipAmount::new(101)?),
        Err(ChipError::CirculatingLimit)
    );
    Ok(())
}

#[test]
fn automatic_candidates_follow_target_cutoff() -> Result<(), ChipError> {
    let targets = [1, 19, 20, 100, 2_000, 100_000];

    let sets = targets.map(Denominations::automatic);

    for (result, expected) in sets.into_iter().zip([
        vec![1],
        vec![1],
        vec![1, 5],
        vec![1, 5, 25],
        vec![1, 5, 25, 100, 500],
        vec![1, 5, 25, 100, 500, 1000, 5000, 25000],
    ]) {
        assert_eq!(result?.values(), expected);
    }
    assert!(Denominations::automatic(0).is_err());
    assert!(Denominations::automatic(100_001).is_err());
    Ok(())
}
