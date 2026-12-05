use super::*;
use backend::protocol::adapter::RoomAdapter;

fn game() -> Result<fake::FakeGame> {
    Ok(fake::FakeGame::new(
        &settings(false)?,
        &[
            grant(0, 2000, false)?,
            grant(2, 2000, false)?,
            grant(5, 2000, false)?,
        ],
    )?)
}

fn assert_prepare_rejected(game: &fake::FakeGame) {
    let before = format!("{game:?}");

    let result = game.prepare_start(hand(2));

    assert_eq!(result, Err(EngineError::HandInProgress));
    assert_eq!(format!("{game:?}"), before);
}

#[test]
fn fake_prepare_start_rejects_when_playing_without_mutation() -> Result {
    let mut game = game()?;
    game.start_hand(game.prepare_start(hand(1))?)?;
    game.apply_action(player(0), fake::Action::Step {})?;
    RoomGame::depart_hand(&mut game, player(2))?;
    game.set_sit_out(player(5), true)?;

    assert_prepare_rejected(&game);
    Ok(())
}

#[test]
fn fake_prepare_start_rejects_when_pending_without_mutation() -> Result {
    let mut game = game()?;
    game.start_hand(game.prepare_start(hand(1))?)?;
    game.apply_action(player(0), fake::Action::Finish {})?;

    assert_prepare_rejected(&game);
    Ok(())
}

#[test]
fn fake_prepare_start_selects_eligible_participants_when_waiting() -> Result {
    let mut game = game()?;
    game.set_sit_out(player(2), true)?;
    game.admit(grant(4, 0, false)?)?;
    let expected = backend::engine::participants::HandStart::new(
        hand(1),
        vec![
            grant(0, 2000, false)?.participant,
            grant(5, 2000, false)?.participant,
        ],
    )?;
    let before = format!("{game:?}");

    let start = game.prepare_start(hand(1))?;

    assert_eq!(start, expected);
    assert_eq!(format!("{game:?}"), before);
    Ok(())
}

#[test]
fn fake_prepare_start_prepares_next_hand_when_exact_outcome_is_committed() -> Result {
    let mut game = game()?;
    let original = game.prepare_start(hand(1))?;
    game.start_hand(original.clone())?;
    game.apply_action(player(0), fake::Action::Finish {})?;
    let identity = game.pending_outcome().ok_or("pending")?.identity();
    game.commit_outcome(identity)?;
    let expected =
        backend::engine::participants::HandStart::new(hand(2), original.participants().to_vec())?;
    let before = format!("{game:?}");

    let start = game.prepare_start(hand(2))?;

    assert_eq!(start, expected);
    assert_eq!(format!("{game:?}"), before);
    game.start_hand(start)?;
    assert_eq!(game.current_actor(), Some(player(0)));
    Ok(())
}

#[test]
fn fake_departure_preserves_actor_when_noncurrent_member_leaves() -> Result {
    let mut game = game()?;
    game.start_hand(game.prepare_start(hand(1))?)?;
    let before = fake::Adapter::encode_view(game.project_for(player(0))?);

    let outcome = RoomGame::depart_hand(&mut game, player(2))?;

    assert_eq!(
        outcome,
        HandDeparture {
            opportunity: ActionOpportunity::Preserved,
            participation: HandParticipation::Dealt,
        }
    );
    assert_eq!(game.current_actor(), Some(player(0)));
    assert_eq!(game.project_for(player(0))?, before);
    assert_eq!(RoomGame::depart_hand(&mut game, player(2))?, outcome);
    assert!(game.pending_outcome().is_none());
    assert_eq!(
        game.release(player(2)).err(),
        Some(EngineError::HandInProgress)
    );
    assert_eq!(game.balance(player(2))?.stack.value(), 2000);
    assert!(!game.is_sitting_out(player(2))?);
    Ok(())
}

#[test]
fn fake_departure_replaces_actor_when_current_member_leaves() -> Result {
    let mut game = game()?;
    game.start_hand(game.prepare_start(hand(1))?)?;

    let outcome = RoomGame::depart_hand(&mut game, player(0))?;

    assert_eq!(
        outcome,
        HandDeparture {
            opportunity: ActionOpportunity::Replaced,
            participation: HandParticipation::Dealt,
        }
    );
    assert_eq!(game.current_actor(), Some(player(2)));
    game.apply_action(player(2), fake::Action::Step {})?;
    assert_eq!(game.project_for(player(2))?.steps, 1);
    Ok(())
}

#[test]
fn fake_departure_freezes_original_participants_when_only_survivor_remains() -> Result {
    let mut game = game()?;
    let start = game.prepare_start(hand(1))?;
    game.start_hand(start.clone())?;
    RoomGame::depart_hand(&mut game, player(0))?;

    let outcome = RoomGame::depart_hand(&mut game, player(5))?;

    assert_eq!(
        outcome,
        HandDeparture {
            opportunity: ActionOpportunity::Replaced,
            participation: HandParticipation::Frozen,
        }
    );
    assert_eq!(game.current_actor(), None);
    let pending = game.pending_outcome().cloned().ok_or("pending")?;
    assert_eq!(pending.start(), &start);
    assert_eq!(pending.results().len(), 3);
    for target in [player(0), player(2), player(5)] {
        assert_eq!(
            RoomGame::depart_hand(&mut game, target)?.participation,
            HandParticipation::Frozen
        );
        assert_eq!(
            game.release(target).err(),
            Some(EngineError::HandInProgress)
        );
        assert_eq!(game.balance(target)?.stack.value(), 2000);
    }
    assert_eq!(game.pending_outcome(), Some(&pending));
    game.commit_outcome(pending.identity())?;
    assert_eq!(
        RoomGame::depart_hand(&mut game, player(2))?.participation,
        HandParticipation::Frozen
    );
    game.start_hand(game.prepare_start(hand(2))?)?;
    assert_eq!(game.current_actor(), Some(player(0)));
    Ok(())
}

#[test]
fn fake_classification_uses_snapshot_membership_when_stack_is_zero_or_hand_is_absent() -> Result {
    let mut game = game()?;
    assert_eq!(
        RoomGame::depart_hand(&mut game, player(0))?.participation,
        HandParticipation::Undealt
    );
    game.admit(grant(4, 0, false)?)?;
    game.start_hand(game.prepare_start(hand(1))?)?;
    game.admit(grant(6, 2000, false)?)?;
    for target in [player(4), player(6)] {
        assert_eq!(
            RoomGame::depart_hand(&mut game, target)?,
            HandDeparture {
                opportunity: ActionOpportunity::Preserved,
                participation: HandParticipation::Undealt,
            }
        );
    }
    let before = game.project_for(player(0))?;
    assert_eq!(
        RoomGame::depart_hand(&mut game, player(9)),
        Err(EngineError::UnknownParticipant(player(9)))
    );
    assert_eq!(game.project_for(player(0))?, before);
    game.apply_action(player(0), fake::Action::Finish {})?;
    let pending = game.pending_outcome().cloned().ok_or("pending")?;
    assert_eq!(
        RoomGame::depart_hand(&mut game, player(6))?.participation,
        HandParticipation::Undealt
    );
    assert_eq!(game.pending_outcome(), Some(&pending));
    Ok(())
}
