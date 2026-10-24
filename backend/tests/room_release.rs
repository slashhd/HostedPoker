//! Atomic between-hand release through the public generic engine boundary.

#[path = "support/release_custom.rs"]
mod custom;
#[path = "support/actor_fake.rs"]
mod fake;
#[path = "support/release_fixture.rs"]
mod fixture;
use backend::{
    engine::{
        errors::EngineError, nlhe::betting::Action, outcome::GameOutcome, traits::GameEngine,
    },
    protocol::adapter::RoomAdapter,
    ws::{game::RoomGame, nlhe::NlheGame},
};
use fixture::{Result, act, denied, game, grant, hand, player, settings};
use openholdem_backend as backend;

#[test]
fn prehand_release_returns_exact_balance_and_preserves_other_seats() -> Result {
    for physical in [false, true] {
        let mut game = game(physical)?;
        let mut expected = game.project_for(player(0))?;
        expected.seats.retain(|seat| seat.player_id != player(2));
        let source = grant(2, 2000, physical)?;

        let released = game.release(player(2))?;

        assert_eq!(released.stack, source.participant.starting_stack());
        assert_eq!(released.inventory, source.inventory);
        assert_eq!(game.project_for(player(0))?, expected);
        assert_eq!(
            game.balance(player(2)).err(),
            Some(EngineError::UnknownParticipant(player(2)))
        );
        let next = game.prepare_start(hand(1))?;
        assert_eq!(
            next.participants()
                .iter()
                .map(|participant| participant.player_id())
                .collect::<Vec<_>>(),
            [player(0), player(5)]
        );
        game.start_hand(next)?;
        let started = game.project_for(player(0))?;
        assert_eq!(started.seats.len(), 2);
        assert_eq!(started.actor, Some(player(0)));
        assert_eq!(
            started
                .seats
                .iter()
                .map(|seat| seat.hand_commitment.value())
                .collect::<Vec<_>>(),
            [10, 20]
        );
    }
    Ok(())
}

#[test]
fn unknown_player_release_is_typed_and_atomic() -> Result {
    let mut game = game(true)?;
    denied(
        &mut game,
        player(4),
        EngineError::UnknownParticipant(player(4)),
    )
}

#[test]
fn playing_release_rejects_dealt_and_undealt_seats() -> Result {
    for physical in [false, true] {
        let mut game = game(physical)?;
        game.start_hand(game.prepare_start(hand(1))?)?;
        game.admit(grant(4, 1234, physical)?)?;

        for target in [player(0), player(2), player(5), player(4)] {
            denied(&mut game, target, EngineError::HandInProgress)?;
        }
    }
    Ok(())
}

#[test]
fn pending_release_preserves_outcome_participants_hash_and_views() -> Result {
    for physical in [false, true] {
        let mut game = game(physical)?;
        game.start_hand(game.prepare_start(hand(1))?)?;
        game.admit(grant(4, 1234, physical)?)?;
        act(&mut game, Action::Fold)?;
        act(&mut game, Action::Fold)?;
        assert!(game.current_actor().is_none());
        assert!(game.pending_outcome().is_some());

        for target in [player(0), player(2), player(5), player(4)] {
            denied(&mut game, target, EngineError::HandInProgress)?;
        }
    }
    Ok(())
}

#[test]
fn blind_only_all_in_pending_release_rejects_without_current_actor() -> Result {
    let mut game = NlheGame::new(
        &settings(false)?,
        &[grant(0, 3, false)?, grant(2, 12, false)?],
        None,
    )?;
    game.start_hand(game.prepare_start(hand(1))?)?;
    game.admit(grant(4, 2000, false)?)?;
    assert!(game.current_actor().is_none());
    assert!(game.pending_outcome().is_some());

    for target in [player(0), player(2), player(4)] {
        denied(&mut game, target, EngineError::HandInProgress)?;
    }
    Ok(())
}

#[test]
fn committed_release_retains_result_and_heads_up_big_blind_progression() -> Result {
    for physical in [false, true] {
        let mut game = game(physical)?;
        game.start_hand(game.prepare_start(hand(1))?)?;
        act(&mut game, Action::Fold)?;
        act(&mut game, Action::Fold)?;
        let identity = game
            .pending_outcome()
            .ok_or("pending")?
            .settlement()
            .identity();
        game.commit_outcome(identity)?;
        let mut expected = game.project_for(player(0))?;
        let result = expected.last_result.clone().ok_or("result")?;
        let balance = game.balance(player(2))?;
        assert_eq!(balance.stack.value(), 1990);
        expected.seats.retain(|seat| seat.player_id != player(2));

        let released = game.release(player(2))?;

        assert_eq!(released.stack, balance.stack);
        assert_eq!(released.inventory, balance.inventory);
        assert_eq!(game.project_for(player(0))?, expected);
        assert_eq!(result.players.len(), 3);
        game.start_hand(game.prepare_start(hand(2))?)?;
        let next = game.project_for(player(0))?;
        assert_eq!(next.last_result, Some(result));
        assert_eq!(next.actor, Some(player(5)));
        assert_eq!(
            next.seats
                .iter()
                .map(|seat| (seat.seat.value(), seat.hand_commitment.value()))
                .collect::<Vec<_>>(),
            [(0, 20), (5, 10)]
        );
    }
    Ok(())
}

#[test]
fn engine_release_allows_empty_roster_without_actor_orphan_policy() -> Result {
    let mut game = NlheGame::new(&settings(false)?, &[grant(0, 2000, false)?], None)?;

    assert_eq!(game.release(player(0))?.stack.value(), 2000);

    assert_eq!(game.project_for(player(0))?.seats, []);
    assert!(game.prepare_start(hand(1)).is_err());
    Ok(())
}

#[test]
fn non_poker_release_obeys_same_between_hand_contract() -> Result {
    let grants = [
        grant(0, 2000, true)?,
        grant(2, 2000, true)?,
        grant(5, 2000, true)?,
    ];
    let mut game = fake::FakeGame::new(&settings(true)?, &grants)?;
    let before = fake::Adapter::encode_view(game.project_for(player(0))?);
    assert_eq!(
        game.release(player(4)).err(),
        Some(EngineError::UnknownParticipant(player(4)))
    );
    assert_eq!(game.project_for(player(0))?, before);

    let released = game.release(player(2))?;

    assert_eq!(released.stack, grants[1].participant.starting_stack());
    assert_eq!(released.inventory, grants[1].inventory);
    let start = game.prepare_start(hand(1))?;
    assert_eq!(start.participants().len(), 2);
    game.start_hand(start)?;
    game.admit(grant(4, 1234, false)?)?;
    let actor = game.current_actor().ok_or("actor")?;
    let before = game.project_for(actor)?;
    for target in [actor, player(4)] {
        assert_eq!(
            game.release(target).err(),
            Some(EngineError::HandInProgress)
        );
        assert_eq!(game.project_for(actor)?, before);
    }
    game.apply_action(actor, fake::Action::Finish {})?;
    let outcome = game.pending_outcome().cloned().ok_or("pending")?;
    for target in [actor, player(4)] {
        assert_eq!(
            game.release(target).err(),
            Some(EngineError::HandInProgress)
        );
        assert_eq!(game.pending_outcome(), Some(&outcome));
    }
    game.commit_outcome(outcome.identity())?;
    let before = game.project_for(player(5))?;
    assert_eq!(game.release(actor)?.stack.value(), 2000);
    assert_eq!(game.project_for(player(5))?, before);
    assert_eq!(
        game.balance(actor).err(),
        Some(EngineError::UnknownParticipant(actor))
    );
    Ok(())
}
