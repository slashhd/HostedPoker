//! Public generic lifecycle contract, exercised without poker or a runtime.

#[path = "support/engine.rs"]
mod support;

#[path = "support/adapter_contract.rs"]
mod adapter_contract;

#[path = "support/award_contract.rs"]
mod award_contract;

#[path = "support/rejection_contract.rs"]
mod rejection_contract;

use openholdem_backend::engine::{
    errors::EngineError,
    outcome::{OutcomeIdentity, PayloadHash},
    traits::GameEngine,
};
use support::{Action, FakeEngine, finish, hand, outcome, player, start};

#[test]
fn non_poker_engine_uses_same_contract() -> Result<(), EngineError> {
    let mut engine = FakeEngine::default();
    engine.start_hand(start(1)?)?;
    assert!(engine.legal_actions(player(1))?);
    engine.apply_action(player(1), Action::Complete)?;
    assert!(!engine.project_for(player(1))?.completed);

    finish(&mut engine)?;

    assert!(engine.project_for(player(1))?.completed);
    assert!(engine.pending_outcome().is_none());
    Ok(())
}

#[test]
fn outcome_cannot_be_committed_before_resolution() -> Result<(), EngineError> {
    let mut engine = FakeEngine::default();
    engine.start_hand(start(1)?)?;
    let identity = outcome(start(1)?)?.identity();
    let before = engine.project_for(player(1))?;

    let result = engine.commit_outcome(identity);

    assert_eq!(result, Err(EngineError::OutcomeNotPending));
    assert_eq!(engine.project_for(player(1))?, before);
    assert_eq!(engine.lifecycle.playing()?, &start(1)?);
    assert!(engine.pending_outcome().is_none());
    assert!(engine.legal_actions(player(1))?);
    Ok(())
}

#[test]
fn wrong_hand_or_hash_preserves_pending_outcome() -> Result<(), EngineError> {
    for wrong_hand in [true, false] {
        let mut engine = FakeEngine::default();
        engine.start_hand(start(1)?)?;
        engine.apply_action(player(1), Action::Complete)?;
        let pending = engine
            .pending_outcome()
            .cloned()
            .ok_or(EngineError::OutcomeNotPending)?;
        let wrong = if wrong_hand {
            OutcomeIdentity::new(hand(2), pending.identity().payload_hash())
        } else {
            OutcomeIdentity::new(hand(1), PayloadHash::from_bytes([255; 32]))
        };

        let result = engine.commit_outcome(wrong);

        assert_eq!(result, Err(EngineError::OutcomeIdentityMismatch));
        assert_eq!(engine.pending_outcome(), Some(&pending));
    }
    Ok(())
}

#[test]
fn double_and_stale_commits_cannot_finalize_another_hand() -> Result<(), EngineError> {
    let mut engine = FakeEngine::default();
    engine.start_hand(start(1)?)?;
    engine.apply_action(player(1), Action::Complete)?;
    let old = outcome(start(1)?)?.identity();
    finish(&mut engine)?;
    assert_eq!(
        engine.commit_outcome(old),
        Err(EngineError::OutcomeNotPending)
    );
    engine.start_hand(start(2)?)?;
    engine.apply_action(player(2), Action::Complete)?;

    let result = engine.commit_outcome(old);

    assert_eq!(result, Err(EngineError::OutcomeIdentityMismatch));
    assert_eq!(
        engine
            .pending_outcome()
            .map(|pending| pending.identity().hand_id()),
        Some(hand(2))
    );
    Ok(())
}

#[test]
fn double_commit_preserves_committed_awards() -> Result<(), EngineError> {
    let mut engine = FakeEngine::default();
    engine.start_hand(start(1)?)?;
    engine.apply_action(player(1), Action::Transfer)?;
    let pending = engine
        .pending_outcome()
        .cloned()
        .ok_or(EngineError::OutcomeNotPending)?;
    finish(&mut engine)?;
    let before = [
        engine.project_for(player(1))?,
        engine.project_for(player(2))?,
    ];

    let result = engine.commit_outcome(pending.identity());

    assert_eq!(result, Err(EngineError::OutcomeNotPending));
    assert_eq!(engine.lifecycle.committed(), Some(&pending));
    assert_eq!(
        [
            engine.project_for(player(1))?,
            engine.project_for(player(2))?
        ],
        before
    );
    Ok(())
}

#[test]
fn stale_commit_preserves_the_next_playing_hand() -> Result<(), EngineError> {
    let mut engine = FakeEngine::default();
    engine.start_hand(start(1)?)?;
    engine.apply_action(player(1), Action::Complete)?;
    let old = outcome(start(1)?)?.identity();
    finish(&mut engine)?;
    engine.start_hand(start(2)?)?;
    let before = engine.project_for(player(1))?;

    let result = engine.commit_outcome(old);

    assert_eq!(result, Err(EngineError::OutcomeNotPending));
    assert_eq!(engine.lifecycle.playing()?, &start(2)?);
    assert_eq!(engine.project_for(player(1))?, before);
    assert!(engine.pending_outcome().is_none());
    Ok(())
}

#[test]
fn invalid_actions_leave_playing_state_unchanged() -> Result<(), EngineError> {
    let mut engine = FakeEngine::default();
    engine.start_hand(start(1)?)?;

    let result = engine.apply_action(player(1), Action::Invalid);

    assert_eq!(result, Err(EngineError::IllegalAction));
    assert_eq!(engine.lifecycle.playing()?, &start(1)?);
    Ok(())
}

#[test]
fn pending_outcome_blocks_actions_and_new_hand() -> Result<(), EngineError> {
    let mut engine = FakeEngine::default();
    engine.start_hand(start(1)?)?;
    engine.apply_action(player(1), Action::Complete)?;
    let pending = engine.pending_outcome().cloned();

    let results = [
        engine.apply_action(player(1), Action::Complete),
        engine.start_hand(start(2)?),
    ];

    assert_eq!(
        results,
        [
            Err(EngineError::HandNotPlaying),
            Err(EngineError::HandInProgress)
        ]
    );
    assert_eq!(engine.pending_outcome(), pending.as_ref());
    Ok(())
}

#[test]
fn altered_participant_snapshot_cannot_resolve_active_hand() -> Result<(), EngineError> {
    use openholdem_backend::engine::{
        money::ChipAmount,
        participants::{HandStart, Participant},
    };
    let mut engine = FakeEngine::default();
    engine.start_hand(start(1)?)?;
    let forged = HandStart::new(
        hand(1),
        vec![Participant::new(player(1), None, ChipAmount::new(200)?)],
    )?;

    let result = engine.lifecycle.resolve(outcome(forged)?);

    assert_eq!(result, Err(EngineError::ParticipantSnapshotMismatch));
    assert_eq!(engine.lifecycle.playing()?, &start(1)?);
    Ok(())
}

#[test]
fn idle_and_committed_states_reject_resolution() -> Result<(), EngineError> {
    let mut engine = FakeEngine::default();
    assert_eq!(
        engine.lifecycle.resolve(outcome(start(1)?)?),
        Err(EngineError::HandNotPlaying)
    );
    engine.start_hand(start(1)?)?;
    engine.apply_action(player(1), Action::Complete)?;
    finish(&mut engine)?;

    let result = engine.lifecycle.resolve(outcome(start(1)?)?);

    assert_eq!(result, Err(EngineError::HandNotPlaying));
    assert!(engine.project_for(player(1))?.completed);
    Ok(())
}

#[test]
fn reused_last_hand_id_is_rejected() -> Result<(), EngineError> {
    let mut engine = FakeEngine::default();
    engine.start_hand(start(1)?)?;
    engine.apply_action(player(1), Action::Complete)?;
    finish(&mut engine)?;

    let result = engine.start_hand(start(1)?);

    assert_eq!(result, Err(EngineError::HandIdReused));
    Ok(())
}
