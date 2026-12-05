use super::*;
use openholdem_backend::engine::{
    chips::{ChangeTable, CirculatingCap, Denominations, Inventory},
    ids::HandId,
    nlhe::{
        betting::{ActionOpportunity, DepartureOutcome},
        seating::{Availability, SeatedPlayer},
        settlement::SettlementError,
        state::HandPreparation,
    },
    outcome::GameOutcome,
};
use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;
use uuid::Uuid;

#[test]
fn departure_rejects_historical_principal_when_seat_is_removed_after_commit() -> TestResult {
    for removed in [1, 0] {
        let mut table = table(&[1000; 2])?;
        start(&mut table)?;
        act(&mut table, 0, Action::Fold)?;
        let identity = table
            .pending_outcome()
            .ok_or("pending")?
            .settlement()
            .identity();
        table.commit_outcome(identity)?;
        table.set_seat(seat(removed), None)?;
        let before = observe(&table)?;
        let committed = table.committed_outcome().cloned();

        let outcome = table.depart_hand(principal(removed), &[]);

        assert_eq!(outcome, Err(BettingError::UnknownPlayer));
        assert_eq!(observe(&table)?, before);
        assert_eq!(table.committed_outcome(), committed.as_ref());
        assert!(table.pending_outcome().is_none());
    }
    Ok(())
}

#[test]
fn departure_remains_frozen_when_survivor_is_seated_after_commit_and_other_seat_removal()
-> TestResult {
    let mut table = table(&[1000; 2])?;
    start(&mut table)?;
    act(&mut table, 0, Action::Fold)?;
    let identity = table
        .pending_outcome()
        .ok_or("pending")?
        .settlement()
        .identity();
    table.commit_outcome(identity)?;
    table.set_seat(seat(0), None)?;
    let before = observe(&table)?;
    let committed = table.committed_outcome().cloned();

    let outcome = table.depart_hand(principal(1), &[])?;

    assert_eq!(outcome, DepartureOutcome::Frozen);
    assert_eq!(observe(&table)?, before);
    assert_eq!(table.committed_outcome(), committed.as_ref());
    assert!(table.pending_outcome().is_none());
    Ok(())
}

#[test]
fn departed_contributions_remain_in_exact_side_pots_when_showdown_is_prepared() -> TestResult {
    let mut table = cumulative()?;
    let snapshot = table.hand().ok_or("hand")?.snapshot().clone();

    let outcome = table.depart_hand(principal(3), &[])?;

    assert_eq!(
        outcome,
        DepartureOutcome::Folded(ActionOpportunity::Preserved)
    );
    assert_eq!(
        table.legal_actions(principal(1))?.call_amount,
        Some(amount(100))
    );
    act(&mut table, 1, Action::Call)?;
    let pending = table.pending_outcome().ok_or("pending")?;
    assert_eq!(pending.settlement().start(), &snapshot);
    let pots: Vec<_> = pending
        .pots()
        .iter()
        .map(|pot| (pot.amount(), pot.eligible().to_vec()))
        .collect();
    assert_eq!(
        pots,
        vec![
            (amount(900), vec![principal(0), principal(1), principal(2)]),
            (amount(150), vec![principal(0), principal(1)]),
        ]
    );
    assert_eq!(
        pending
            .players()
            .iter()
            .map(|player| player.stack().value())
            .sum::<u64>(),
        2525
    );
    Ok(())
}

#[test]
fn departure_rolls_back_runout_when_physical_settlement_fails() -> TestResult {
    let cap = CirculatingCap::new(10_000)?;
    let denominations = Denominations::new(&[1, 3, 4])?;
    let solver = ChangeTable::custom(&denominations, cap)?;
    let undersized = ChangeTable::custom(&denominations, CirculatingCap::new(100)?)?;
    let mut table = table(&[1000, 1000, 100])?;
    for (index, count) in [250, 250, 25].into_iter().enumerate() {
        let participant = table
            .seats()
            .get(index)
            .and_then(Option::as_ref)
            .ok_or("seat")?
            .participant();
        table.set_seat(
            seat(index),
            Some(SeatedPlayer::new(
                participant,
                Some(Inventory::new(&denominations, &[0, 0, count], cap)?),
                Availability::Ready,
            )?),
        )?;
    }
    table.start_hand_with_entropy(
        HandPreparation::new(HandId::from_uuid(Uuid::from_u128(1)), &[&solver]),
        &mut ChaCha20Rng::from_seed([31; 32]),
    )?;
    // The SB calls first; the all-in BB is skipped before the button calls.
    for index in [1, 0] {
        table.apply_action(
            principal(index),
            ActionRequest::new(Action::Call).with_solver(&solver),
        )?;
    }
    let before = observe(&table)?;

    let outcome = table.depart_hand(principal(0), &[&undersized]);

    assert!(matches!(
        outcome,
        Err(BettingError::Settlement(SettlementError::Chips(_)))
    ));
    assert_eq!(observe(&table)?, before);
    assert!(table.pending_outcome().is_none());
    table.depart_hand(principal(0), &[&solver])?;
    let mut reference = super::table(&[1000, 1000, 100])?;
    start(&mut reference)?;
    act(&mut reference, 1, Action::Call)?;
    act(&mut reference, 0, Action::Call)?;
    act(&mut reference, 1, Action::Fold)?;
    assert_eq!(
        table.hand().ok_or("hand")?.deal().board(),
        reference.hand().ok_or("hand")?.deal().board()
    );
    Ok(())
}
