use super::support::{Action, FakeEngine, hand, outcome, player, start};
use openholdem_backend::engine::{
    errors::EngineError,
    ids::UserId,
    money::ChipAmount,
    participants::{HandStart, Participant},
    traits::GameEngine,
};
use uuid::Uuid;

#[test]
fn idle_commit_preserves_idle_state() -> Result<(), EngineError> {
    let mut engine = FakeEngine::default();
    let identity = outcome(start(1)?)?.identity();

    let result = engine.commit_outcome(identity);

    assert_eq!(result, Err(EngineError::OutcomeNotPending));
    assert_eq!(engine.lifecycle.playing(), Err(EngineError::HandNotPlaying));
    assert!(engine.pending_outcome().is_none());
    assert!(engine.lifecycle.committed().is_none());
    Ok(())
}

#[test]
fn unknown_actor_cannot_resolve_a_hand() -> Result<(), EngineError> {
    let mut engine = FakeEngine::default();
    engine.start_hand(start(1)?)?;

    let result = engine.apply_action(player(99), Action::Complete);

    assert_eq!(result, Err(EngineError::UnknownParticipant(player(99))));
    assert_eq!(engine.lifecycle.playing()?, &start(1)?);
    assert!(engine.pending_outcome().is_none());
    Ok(())
}

#[test]
fn active_hand_cannot_be_replaced() -> Result<(), EngineError> {
    let mut engine = FakeEngine::default();
    engine.start_hand(start(1)?)?;

    let result = engine.start_hand(start(2)?);

    assert_eq!(result, Err(EngineError::HandInProgress));
    assert_eq!(engine.lifecycle.playing()?, &start(1)?);
    Ok(())
}

#[test]
fn changed_hand_user_or_starting_stack_cannot_resolve() -> Result<(), EngineError> {
    let original_user = UserId::from_uuid(Uuid::from_u128(11));
    for (hand_id, user, first_stack) in [
        (hand(2), Some(original_user), 100),
        (hand(1), None, 100),
        (hand(1), Some(UserId::from_uuid(Uuid::from_u128(12))), 100),
        (hand(1), Some(original_user), 90),
    ] {
        let mut engine = FakeEngine::default();
        engine.start_hand(start(1)?)?;
        let changed = HandStart::new(
            hand_id,
            vec![
                Participant::new(player(1), user, ChipAmount::new(first_stack)?),
                Participant::new(player(2), None, ChipAmount::new(100)?),
            ],
        )?;

        let result = engine.lifecycle.resolve(outcome(changed)?);

        assert_eq!(result, Err(EngineError::ParticipantSnapshotMismatch));
        assert_eq!(engine.lifecycle.playing()?, &start(1)?);
    }
    Ok(())
}

#[test]
fn pending_resolution_cannot_replace_frozen_outcome() -> Result<(), EngineError> {
    let mut engine = FakeEngine::default();
    engine.start_hand(start(1)?)?;
    engine.apply_action(player(1), Action::Transfer)?;
    let pending = engine.pending_outcome().cloned();

    let result = engine.lifecycle.resolve(outcome(start(1)?)?);

    assert_eq!(result, Err(EngineError::HandNotPlaying));
    assert_eq!(engine.pending_outcome(), pending.as_ref());
    Ok(())
}
