//! Recursive recipient entitlements through the real engine and version-one DTOs.

#[path = "state_masking/blinds.rs"]
mod blinds;
#[path = "state_masking/edges.rs"]
mod edges;
#[path = "state_masking/support.rs"]
mod support;

use openholdem_backend::{
    engine::{
        errors::EngineError,
        nlhe::{
            betting::{Action, ActionRequest, BettingPhase},
            seating::{Availability, SeatedPlayer},
        },
        outcome::{GameOutcome, OutcomeIdentity, PayloadHash},
        participants::Participant,
    },
    protocol::{
        dto::counts::V1,
        events::ServerMessage,
        nlhe::{betting_error, engine_error},
    },
};
use support::{
    TestResult, act, actor, amount, capture_all, hand_id, principal, seat, snapshot, table,
};

#[test]
fn own_cards_and_legitimate_showdown_are_projected() -> TestResult {
    let mut table = table(3)?;
    table.set_seat(
        seat(9),
        Some(SeatedPlayer::new(
            Participant::new(principal(9), None, amount(100)),
            None,
            Availability::Ready,
        )?),
    )?;

    capture_all(&table, false)?;
    act(&mut table, Action::RaiseTo(amount(6)))?;
    capture_all(&table, false)?;
    act(&mut table, Action::Call)?;
    act(&mut table, Action::Call)?;
    for board_count in [3, 4, 5] {
        assert_eq!(
            table.hand().ok_or("hand")?.deal().board().len(),
            board_count
        );
        capture_all(&table, false)?;
        act(&mut table, Action::Check)?;
        act(&mut table, Action::Check)?;
        act(&mut table, Action::Check)?;
    }
    capture_all(&table, true)?;
    let pending = table.pending_outcome().ok_or("pending")?;
    let identity = pending.settlement().identity();
    assert!(snapshot(&table, principal(0))?.last_result.is_none());
    table.commit_outcome(identity)?;
    capture_all(&table, true)?;
    assert_eq!(
        snapshot(&table, principal(9))?
            .last_result
            .ok_or("result")?
            .players
            .len(),
        3
    );
    Ok(())
}

#[test]
fn opponents_folded_cards_deck_and_errors_never_leak() -> TestResult {
    let mut table = table(3)?;
    let before = snapshot(&table, principal(1))?;

    let rejected = table
        .apply_action(principal(0), ActionRequest::new(Action::AllIn))
        .err()
        .ok_or("wrong turn accepted")?;
    let message = ServerMessage::Error {
        protocol_version: V1,
        error: betting_error(&rejected),
    };
    let value = serde_json::to_value(&message)?;
    assert_eq!(support::card_strings(&value).len(), 0);
    assert_eq!(
        value
            .pointer("/error/type")
            .and_then(serde_json::Value::as_str),
        Some("STALE_TURN")
    );
    let unchanged = snapshot(&table, principal(1))? == before;
    assert!(unchanged);
    capture_all(&table, false)?;
    act(&mut table, Action::Fold)?;
    capture_all(&table, false)?;
    act(&mut table, Action::AllIn)?;
    capture_all(&table, false)?;
    act(&mut table, Action::Call)?;
    capture_all(&table, true)?;
    let identity = table
        .pending_outcome()
        .ok_or("pending")?
        .settlement()
        .identity();
    let held = snapshot(&table, principal(0))?;
    let wrong = OutcomeIdentity::new(hand_id(987), PayloadHash::from_bytes([99; 32]));
    let rejected = table
        .commit_outcome(wrong)
        .err()
        .ok_or("wrong receipt accepted")?;
    assert_eq!(
        engine_error(&rejected),
        engine_error(&EngineError::OutcomeIdentityMismatch)
    );
    let unchanged = snapshot(&table, principal(0))? == held;
    assert!(unchanged);
    capture_all(&table, true)?;
    table.commit_outcome(identity)?;
    capture_all(&table, true)?;
    Ok(())
}

#[test]
fn fold_win_keeps_winner_private_for_every_recipient() -> TestResult {
    let mut table = table(10)?;

    while let BettingPhase::Acting(_) = table.hand().ok_or("hand")?.betting().phase() {
        act(&mut table, Action::Fold)?;
        capture_all(&table, false)?;
    }
    assert_eq!(table.hand().ok_or("hand")?.deal().board().len(), 0);
    let identity = table
        .pending_outcome()
        .ok_or("pending")?
        .settlement()
        .identity();
    table.commit_outcome(identity)?;
    capture_all(&table, false)?;
    assert_eq!(
        snapshot(&table, principal(10))?.recipient.own_cards.len(),
        0
    );
    Ok(())
}

#[test]
fn legal_bounds_are_only_projected_to_the_current_actor() -> TestResult {
    let mut table = table(10)?;

    for _ in 0..20 {
        let current = actor(&table)?;
        let expected = table.legal_actions(current)?;
        let snapshot = snapshot(&table, current)?;
        let actions = serde_json::to_value(snapshot.recipient.legal_actions)?;
        let raise =
            actions.as_array().ok_or("actions")?.iter().find(|action| {
                action.get("type").and_then(serde_json::Value::as_str) == Some("raise")
            });
        assert_eq!(raise.is_some(), expected.raise_to.is_some());
        if let (Some(raise), Some(bounds)) = (raise, expected.raise_to) {
            assert_eq!(
                raise
                    .get("minimumToAmount")
                    .and_then(serde_json::Value::as_str),
                Some(bounds.minimum().to_string().as_str())
            );
            assert_eq!(
                raise
                    .get("maximumToAmount")
                    .and_then(serde_json::Value::as_str),
                Some(bounds.maximum().to_string().as_str())
            );
        }
        capture_all(&table, false)?;
        act(
            &mut table,
            if expected.can_check {
                Action::Check
            } else {
                Action::Call
            },
        )?;
    }
    Ok(())
}
