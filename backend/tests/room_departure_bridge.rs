//! Hand-only departure bridges retain ownership and frozen accounting.

#[path = "support/actor_fake.rs"]
mod fake;
#[path = "room_departure/fake.rs"]
mod fake_departure;
#[path = "support/release_fixture.rs"]
mod fixture;
#[path = "room_departure/physical.rs"]
mod physical;

use backend::{
    engine::{
        errors::EngineError,
        nlhe::{betting::Action, view::SeatStatus},
        outcome::GameOutcome,
        traits::GameEngine,
    },
    ws::game::{ActionOpportunity, HandDeparture, HandParticipation, RoomGame},
};
use fixture::{Result, act, game, grant, hand, player, settings};
use openholdem_backend as backend;

#[test]
fn noncurrent_departure_preserves_opportunity_and_accounting_when_actor_still_owes() -> Result {
    for physical in [false, true] {
        let mut game = game(physical)?;
        game.start_hand(game.prepare_start(hand(1))?)?;
        let before = game.project_for(player(2))?;
        let balance = game.balance(player(0))?;

        let outcome = RoomGame::depart_hand(&mut game, player(0))?;

        assert_eq!(
            outcome,
            HandDeparture {
                opportunity: ActionOpportunity::Preserved,
                participation: HandParticipation::Dealt,
            }
        );
        let after = game.project_for(player(2))?;
        assert_eq!(after.actor, before.actor);
        assert_eq!(after.legal_actions, before.legal_actions);
        assert_eq!(after.own_cards, before.own_cards);
        assert_eq!(after.board, before.board);
        let mut expected = before.seats;
        expected
            .iter_mut()
            .find(|s| s.player_id == player(0))
            .ok_or("seat")?
            .status = SeatStatus::Folded;
        assert_eq!(after.seats, expected);
        assert_eq!(game.balance(player(0))?.stack, balance.stack);
        assert_eq!(game.balance(player(0))?.inventory, balance.inventory);
        assert!(!game.is_sitting_out(player(0))?);
        assert!(game.pending_outcome().is_none());
        fixture::denied(&mut game, player(0), EngineError::HandInProgress)?;
    }
    Ok(())
}

#[test]
fn current_departure_replaces_opportunity_when_next_participant_must_act() -> Result {
    let mut game = game(false)?;
    game.start_hand(game.prepare_start(hand(1))?)?;
    assert_eq!(game.current_actor(), Some(player(2)));

    let outcome = RoomGame::depart_hand(&mut game, player(2))?;

    assert_eq!(
        outcome,
        HandDeparture {
            opportunity: ActionOpportunity::Replaced,
            participation: HandParticipation::Dealt,
        }
    );
    assert_eq!(game.current_actor(), Some(player(5)));
    assert_eq!(game.project_for(player(0))?.seats.len(), 3);
    Ok(())
}

#[test]
fn repeated_folded_and_all_in_departures_preserve_opportunity_when_hand_is_live() -> Result {
    for physical in [false, true] {
        let mut game = game(physical)?;
        game.start_hand(game.prepare_start(hand(1))?)?;
        act(&mut game, Action::AllIn)?;
        let before = game.project_for(player(0))?;

        let outcome = RoomGame::depart_hand(&mut game, player(2))?;

        assert_eq!(
            outcome,
            HandDeparture {
                opportunity: ActionOpportunity::Preserved,
                participation: HandParticipation::Dealt,
            }
        );
        assert_eq!(game.project_for(player(0))?, before);
        let mut folded = fixture::game(physical)?;
        folded.start_hand(folded.prepare_start(hand(1))?)?;
        act(&mut folded, Action::Fold)?;
        let before = folded.project_for(player(0))?;
        assert_eq!(RoomGame::depart_hand(&mut folded, player(2))?, outcome);
        assert_eq!(folded.project_for(player(0))?, before);
    }
    Ok(())
}

#[test]
fn undealt_departure_preserves_state_when_no_hand_or_zero_stack_reservation_exists() -> Result {
    let mut game = game(false)?;
    let before = game.project_for(player(0))?;

    let absent = RoomGame::depart_hand(&mut game, player(0))?;

    assert_eq!(
        absent,
        HandDeparture {
            opportunity: ActionOpportunity::Preserved,
            participation: HandParticipation::Undealt,
        }
    );
    assert_eq!(game.project_for(player(0))?, before);
    game.start_hand(game.prepare_start(hand(1))?)?;
    for stack in [0, 2000] {
        let index = if stack == 0 { 4 } else { 3 };
        game.admit(grant(index, stack, false)?)?;
        let before = game.project_for(player(0))?;
        assert_eq!(RoomGame::depart_hand(&mut game, player(index))?, absent);
        assert_eq!(game.project_for(player(0))?, before);
    }
    Ok(())
}

#[test]
fn unknown_departure_is_atomic_when_waiting_playing_or_frozen() -> Result {
    let mut game = game(false)?;
    for phase in 0..3 {
        match phase {
            0 => {}
            1 => game.start_hand(game.prepare_start(hand(1))?)?,
            _ => {
                act(&mut game, Action::Fold)?;
                act(&mut game, Action::Fold)?;
            }
        }
        let before = game.project_for(player(0))?;
        let pending = game.pending_outcome().cloned();

        let result = RoomGame::depart_hand(&mut game, player(9));

        assert_eq!(result, Err(EngineError::UnknownParticipant(player(9))));
        assert_eq!(game.project_for(player(0))?, before);
        assert_eq!(game.pending_outcome(), pending.as_ref());
    }
    Ok(())
}

#[test]
fn frozen_departure_retains_exact_outcome_when_pending_and_committed() -> Result {
    for physical in [false, true] {
        let mut game = game(physical)?;
        game.start_hand(game.prepare_start(hand(1))?)?;
        act(&mut game, Action::Fold)?;
        act(&mut game, Action::Fold)?;
        let pending = game.pending_outcome().cloned().ok_or("pending")?;
        let before = game.project_for(player(0))?;

        for target in [player(0), player(2), player(5)] {
            assert_eq!(
                RoomGame::depart_hand(&mut game, target)?,
                HandDeparture {
                    opportunity: ActionOpportunity::Preserved,
                    participation: HandParticipation::Frozen,
                }
            );
        }

        assert_eq!(game.pending_outcome(), Some(&pending));
        assert_eq!(game.project_for(player(0))?, before);
        game.commit_outcome(pending.settlement().identity())?;
        let before = game.project_for(player(0))?;
        assert_eq!(
            RoomGame::depart_hand(&mut game, player(5))?.participation,
            HandParticipation::Frozen
        );
        assert_eq!(game.project_for(player(0))?, before);
        assert_eq!(game.prepare_start(hand(2))?.participants().len(), 3);
    }
    Ok(())
}
