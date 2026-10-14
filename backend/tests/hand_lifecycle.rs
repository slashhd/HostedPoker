//! Public hand-start, membership and forced-contribution contracts.

mod hand_lifecycle {
    mod failures;
    pub mod fixtures;
    mod inventory;
}

use hand_lifecycle::fixtures::*;
use openholdem_backend::engine::{
    nlhe::{seating::Positions, state::StartError},
    types::PlayerStatus,
};

#[test]
fn heads_up_and_multiway_blind_order_are_correct() -> TestResult {
    for (occupied, expected) in [
        (vec![0, 1], (0, 0, 1, 0, 1)),
        (vec![0, 2, 5], (0, 2, 5, 0, 2)),
        (vec![1, 3, 4, 5], (1, 3, 4, 5, 3)),
    ] {
        let mut table = table(6)?;
        for &index in &occupied {
            table.set_seat(seat(index)?, Some(player(index, 100)?))?;
        }

        table.start_hand_with_entropy(HandPreparation::new(hand(1), &[]), &mut entropy())?;

        let current = table.hand().ok_or("missing hand")?;
        let positions = current.positions();
        assert_eq!(
            (
                positions.button().value(),
                positions.small_blind().value(),
                positions.big_blind().value(),
                positions.preflop_first().value(),
                positions.postflop_first().value()
            ),
            expected
        );
        assert_eq!(current.snapshot().participants().len(), occupied.len());
        for participant in current.snapshot().participants() {
            assert_eq!(participant.starting_stack(), amount(100)?);
        }
        assert_eq!(
            current.player(positions.small_blind())?.committed(),
            amount(10)?
        );
        assert_eq!(
            current.player(positions.big_blind())?.committed(),
            amount(20)?
        );
        assert!(
            current
                .players()
                .iter()
                .all(|player| player.last_acted_wager().is_none())
        );
    }
    Ok(())
}

#[test]
fn insufficient_ready_players_and_mid_hand_participant_changes_are_rejected() -> TestResult {
    let mut table = table(6)?;
    table.set_seat(seat(0)?, Some(player(0, 100)?))?;
    let before = table.seats().to_vec();
    assert_eq!(
        table.start_hand_with_entropy(HandPreparation::new(hand(1), &[]), &mut entropy()),
        Err(StartError::InsufficientPlayers)
    );
    assert_eq!(table.seats(), before);
    assert!(table.hand().is_none());
    table.set_seat(seat(3)?, Some(player(3, 100)?))?;
    table.start_hand_with_entropy(HandPreparation::new(hand(1), &[]), &mut entropy())?;
    let snapshot = table.hand().ok_or("missing hand")?.snapshot().clone();

    let result = table.set_seat(seat(3)?, Some(player(4, 500)?));

    assert_eq!(result, Err(StartError::ParticipantLocked));
    assert_eq!(
        table.set_seat(seat(0)?, None),
        Err(StartError::ParticipantLocked)
    );
    assert_eq!(
        table.start_hand_with_entropy(HandPreparation::new(hand(2), &[]), &mut entropy()),
        Err(StartError::HandInProgress)
    );
    table.set_seat(seat(5)?, Some(player(5, 200)?))?;
    table.set_availability(seat(0)?, Availability::SittingOut)?;
    assert_eq!(table.hand().ok_or("missing hand")?.snapshot(), &snapshot);
    assert_eq!(table.hand().ok_or("missing hand")?.players().len(), 2);
    Ok(())
}

#[test]
fn short_blinds_are_all_in_without_voluntary_action() -> TestResult {
    let mut table = table(2)?;
    table.set_seat(seat(0)?, Some(player(0, 3)?))?;
    table.set_seat(seat(1)?, Some(player(1, 12)?))?;

    table.start_hand_with_entropy(HandPreparation::new(hand(1), &[]), &mut entropy())?;

    let current = table.hand().ok_or("missing hand")?;
    for (index, debit) in [(0, 3), (1, 12)] {
        let player = current.player(seat(index)?)?;
        assert_eq!(player.stack(), amount(0)?);
        assert_eq!(player.committed(), amount(debit)?);
        assert_eq!(player.status(), PlayerStatus::AllIn);
        assert_eq!(player.last_acted_wager(), None);
    }
    assert_eq!(current.total_value()?, amount(15)?);
    Ok(())
}

#[test]
fn heads_up_transition_advances_prior_big_blind_even_when_button_survives() -> TestResult {
    let prior = Positions::advance(&[seat(0)?, seat(2)?, seat(5)?], None)?;

    let next = Positions::advance(&[seat(0)?, seat(5)?], Some(prior))?;

    assert_eq!(next.big_blind(), seat(0)?);
    assert_eq!(next.button(), seat(5)?);
    let following = Positions::advance(&[seat(0)?, seat(5)?], Some(next))?;
    assert_eq!(following.big_blind(), seat(5)?);
    assert_eq!(following.button(), seat(0)?);
    Ok(())
}

#[test]
fn reserved_player_is_dealt_only_in_next_valid_hand_with_prior_positions() -> TestResult {
    let mut first = table(6)?;
    first.set_seat(seat(0)?, Some(player(0, 100)?))?;
    first.set_seat(seat(2)?, Some(player(2, 100)?))?;
    first.start_hand_with_entropy(HandPreparation::new(hand(1), &[]), &mut entropy())?;
    first.set_seat(seat(5)?, Some(player(5, 100)?))?;
    first.set_availability(seat(0)?, Availability::SittingOut)?;
    let previous = first.hand().ok_or("missing hand")?.positions();
    let mut next = table_after(6, Some(previous))?;
    for (index, source) in first.seats().iter().enumerate() {
        next.set_seat(seat(index)?, source.clone())?;
    }

    next.start_hand_with_entropy(HandPreparation::new(hand(2), &[]), &mut entropy())?;

    let current = next.hand().ok_or("missing next hand")?;
    assert_eq!(
        first.hand().ok_or("missing original hand")?.players().len(),
        2
    );
    assert_eq!(
        current
            .players()
            .iter()
            .map(|player| player.seat().value())
            .collect::<Vec<_>>(),
        [2, 5]
    );
    assert_eq!(current.positions().big_blind(), seat(5)?);
    assert_eq!(current.positions().button(), seat(2)?);
    Ok(())
}

#[test]
fn transition_to_heads_up_advances_even_when_prior_big_blind_left() -> TestResult {
    let prior = Positions::advance(&[seat(0)?, seat(2)?, seat(5)?], None)?;

    let next = Positions::advance(&[seat(0)?, seat(2)?], Some(prior))?;

    assert_eq!(next.big_blind(), seat(0)?);
    assert_eq!(next.button(), seat(2)?);
    Ok(())
}
