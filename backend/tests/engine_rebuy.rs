//! Engine-only zero-stack rebuy policy, inventory and retained-hand contracts.

#[path = "hand_lifecycle/fixtures.rs"]
mod fixtures;
mod engine_rebuy {
    mod failures;
    mod inventory;
}

use fixtures::*;
use openholdem_backend::engine::{
    errors::EngineError,
    nlhe::{
        betting::{Action, ActionRequest},
        seating::Positions,
        state::StartError,
    },
    outcome::GameOutcome,
};

#[test]
fn numeric_rebuy_preserves_identity_availability_and_accepts_inclusive_bounds() -> TestResult {
    for availability in [
        Availability::Ready,
        Availability::Waiting,
        Availability::SittingOut,
    ] {
        for value in [100, 1000] {
            let mut table = table(6)?;
            let original = player(4, 0)?;
            table.set_seat(seat(4)?, Some(original.clone()))?;
            table.set_availability(seat(4)?, availability)?;

            let solver = table.rebuy(seat(4)?, amount(value)?)?;

            let current = table
                .seats()
                .get(4)
                .and_then(Option::as_ref)
                .ok_or("seat")?;
            assert_eq!(
                current.participant().player_id(),
                original.participant().player_id()
            );
            assert_eq!(
                current.participant().user_id(),
                original.participant().user_id()
            );
            assert_eq!(current.participant().starting_stack(), amount(value)?);
            assert_eq!(current.availability(), availability);
            assert_eq!(current.eligible(), availability == Availability::Ready);
            assert!(current.inventory().is_none());
            assert!(solver.is_none());
            assert!(table.hand().is_none());
            assert_eq!(table.seats().iter().flatten().count(), 1);
        }
    }
    Ok(())
}

#[test]
fn committed_rebuy_preserves_frozen_result_and_next_hand_positions() -> TestResult {
    let mut table = table(6)?;
    for index in [0, 2] {
        table.set_seat(seat(index)?, Some(player(index, 100)?))?;
    }
    table.start_hand_with_entropy(HandPreparation::new(hand(1), &[]), &mut entropy())?;
    for (index, action) in [(0, Action::AllIn), (2, Action::Call)] {
        table.apply_action(
            player(index, 100)?.participant().player_id(),
            ActionRequest::new(action),
        )?;
    }
    let identity = table
        .pending_outcome()
        .ok_or("pending")?
        .settlement()
        .identity();
    table.commit_outcome(identity)?;
    let frozen = table.hand().ok_or("hand")?.snapshot().clone();
    let players = table.hand().ok_or("hand")?.players().to_vec();
    let prior = table.hand().ok_or("hand")?.positions();
    let outcome = table.committed_outcome().cloned();
    let loser = players
        .iter()
        .find(|player| player.stack() == openholdem_backend::engine::money::ChipAmount::ZERO)
        .ok_or("loser")?;
    let principal = loser.participant().player_id();
    let target = loser.seat();
    let mut expected = table.project_for(principal)?;
    expected
        .seats
        .iter_mut()
        .find(|seat| seat.seat == target)
        .ok_or("seat")?
        .stack = amount(100)?;

    assert!(table.rebuy(target, amount(100)?)?.is_none());

    assert_eq!(table.project_for(principal)?, expected);
    assert_eq!(table.hand().ok_or("hand")?.snapshot(), &frozen);
    assert_eq!(table.hand().ok_or("hand")?.players(), players);
    assert_eq!(table.committed_outcome(), outcome.as_ref());
    assert!(table.pending_outcome().is_none());
    assert_eq!(
        table.commit_outcome(identity),
        Err(EngineError::OutcomeNotPending)
    );
    table.start_hand_with_entropy(HandPreparation::new(hand(2), &[]), &mut entropy())?;
    assert_eq!(
        table.hand().ok_or("next hand")?.positions(),
        Positions::advance(&[seat(0)?, seat(2)?], Some(prior))?
    );
    assert_eq!(
        table
            .hand()
            .ok_or("next hand")?
            .snapshot()
            .participant(principal)?
            .starting_stack(),
        amount(100)?
    );
    Ok(())
}

#[test]
fn rebuy_does_not_make_waiting_or_sitting_out_seats_dealable() -> TestResult {
    for availability in [Availability::Waiting, Availability::SittingOut] {
        let mut table = table(6)?;
        table.set_seat(seat(0)?, Some(player(0, 100)?))?;
        table.set_seat(seat(5)?, Some(player(5, 0)?))?;
        table.set_availability(seat(5)?, availability)?;

        table.rebuy(seat(5)?, amount(100)?)?;

        assert_eq!(
            table
                .seats()
                .get(5)
                .and_then(Option::as_ref)
                .ok_or("seat")?
                .participant()
                .starting_stack(),
            amount(100)?
        );
        assert_eq!(
            table.start_hand_with_entropy(HandPreparation::new(hand(1), &[]), &mut entropy()),
            Err(StartError::InsufficientPlayers)
        );
        assert_eq!(
            table
                .seats()
                .get(5)
                .and_then(Option::as_ref)
                .ok_or("seat")?
                .availability(),
            availability
        );
    }
    Ok(())
}
