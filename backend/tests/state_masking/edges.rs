use super::support::{
    self, TestResult, act, amount, capture_all, hand_id, principal, snapshot, table,
};
use openholdem_backend::{
    engine::{
        errors::EngineError,
        ids::UserId,
        nlhe::{
            betting::{Action, BettingError, BettingPhase},
            state::HandPreparation,
        },
        outcome::{GameOutcome, OutcomeIdentity, PayloadHash},
    },
    protocol::{
        dto::{
            counts::V1,
            views::{Phase, SettlementStatus},
        },
        events::ServerMessage,
        nlhe::{betting_error, encode_view, engine_error},
    },
};
use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;

#[test]
fn last_committed_result_survives_new_hand_and_failed_receipts() -> TestResult {
    let mut table = table(3)?;
    act(&mut table, Action::Fold)?;
    act(&mut table, Action::Fold)?;
    let identity = table
        .pending_outcome()
        .ok_or("pending")?
        .settlement()
        .identity();
    table.commit_outcome(identity)?;
    let first = snapshot(&table, principal(0))?
        .last_result
        .ok_or("result")?;

    table.start_hand_with_entropy(
        HandPreparation::new(hand_id(2), &[]),
        &mut ChaCha20Rng::seed_from_u64(22),
    )?;

    assert_eq!(
        snapshot(&table, principal(0))?.last_result.as_ref(),
        Some(&first)
    );
    assert!(table.committed_outcome().is_none());
    capture_all(&table, false)?;
    act(&mut table, Action::Fold)?;
    act(&mut table, Action::Fold)?;
    let held = snapshot(&table, principal(0))?;
    let wrong = table
        .commit_outcome(identity)
        .err()
        .ok_or("stale accepted")?;
    assert_eq!(wrong, EngineError::OutcomeIdentityMismatch);
    let unchanged = snapshot(&table, principal(0))? == held;
    assert!(unchanged);
    assert_eq!(held.last_result.as_ref(), Some(&first));
    let pending = table
        .pending_outcome()
        .ok_or("pending")?
        .settlement()
        .identity();
    let wrong_hash = OutcomeIdentity::new(pending.hand_id(), PayloadHash::from_bytes([7; 32]));
    assert!(table.commit_outcome(wrong_hash).is_err());
    capture_all(&table, false)?;
    let mut failure = snapshot(&table, principal(0))?;
    failure.phase = Phase::PersistenceFailed {};
    failure.settlement = SettlementStatus::Failed {
        hand_id: hand_id(2).into(),
    };
    let failure = serde_json::to_value(failure)?;
    assert_eq!(
        failure
            .pointer("/lastResult/handId")
            .and_then(serde_json::Value::as_str),
        Some(hand_id(1).to_string().as_str())
    );
    assert_eq!(
        failure
            .pointer("/settlement/type")
            .and_then(serde_json::Value::as_str),
        Some("failed")
    );
    assert_eq!(
        failure.get("seats"),
        Some(&serde_json::to_value(&held.seats)?)
    );
    table.commit_outcome(pending)?;
    let second = snapshot(&table, principal(0))?
        .last_result
        .ok_or("second result")?;
    assert_eq!(second.hand_id.0, hand_id(2));
    assert!(table.commit_outcome(pending).is_err());
    assert_eq!(
        snapshot(&table, principal(0))?.last_result.as_ref(),
        Some(&second)
    );
    Ok(())
}

#[test]
fn every_table_size_masks_each_street_and_all_in_runout() -> TestResult {
    for count in 2..=10 {
        let mut table = table(count)?;
        loop {
            capture_all(&table, false)?;
            let legal = table.legal_actions(support::actor(&table)?)?;
            let river = table.hand().ok_or("hand")?.deal().board().len() == 5;
            act(
                &mut table,
                if river {
                    Action::AllIn
                } else if legal.can_check {
                    Action::Check
                } else {
                    Action::Call
                },
            )?;
            match table.hand().ok_or("hand")?.betting().phase() {
                BettingPhase::Acting(_) => {}
                BettingPhase::Complete(_) => break,
            }
        }
        capture_all(&table, true)?;
        assert!(snapshot(&table, principal(10))?.last_result.is_none());
    }
    Ok(())
}

#[test]
fn sanitized_errors_serialize_no_diagnostic_values() -> TestResult {
    let private_user = UserId::from_uuid(uuid::Uuid::from_u128(9999));
    let errors = [
        EngineError::DuplicateUser(private_user),
        EngineError::UnknownParticipant(principal(0)),
        EngineError::DuplicatePlayer(principal(0)),
        EngineError::OutcomeIdentityMismatch,
    ];

    for error in errors {
        let sanitized = engine_error(&error);
        let value = serde_json::to_value(ServerMessage::Error {
            protocol_version: V1,
            error: sanitized.clone(),
        })?;
        assert_eq!(support::card_strings(&value).len(), 0);
        assert_eq!(
            value.get("error"),
            Some(&serde_json::json!({"type": match sanitized {
                openholdem_backend::protocol::errors::ProtocolError::Forbidden {} => "FORBIDDEN",
                _ => "INTERNAL",
            }}))
        );
        assert!(!serde_json::to_string(&value)?.contains(&private_user.to_string()));
        assert!(!serde_json::to_string(&value)?.contains(&principal(0).to_string()));
    }
    let diagnostic = BettingError::Deck(
        openholdem_backend::engine::nlhe::deck::DeckError::Exhausted {
            requested: 8,
            remaining: 1,
        },
    );
    assert_eq!(
        serde_json::to_value(betting_error(&diagnostic))?,
        serde_json::json!({"type":"INTERNAL"})
    );
    let table = table(2)?;
    assert_eq!(
        serde_json::to_value(
            encode_view(table.project_for(principal(0))?, &[])
                .err()
                .ok_or("metadata accepted")?
        )?,
        serde_json::json!({"type":"INTERNAL"})
    );
    Ok(())
}

#[test]
fn illegal_current_actor_target_does_not_change_any_recipient_capture() -> TestResult {
    let mut table = table(3)?;
    let before: Vec<_> = (0..=10)
        .map(|index| snapshot(&table, principal(index)))
        .collect::<Result<_, _>>()?;

    let rejected = act(&mut table, Action::RaiseTo(amount(3)));

    assert!(rejected.is_err());
    let after: Vec<_> = (0..=10)
        .map(|index| snapshot(&table, principal(index)))
        .collect::<Result<_, _>>()?;
    let unchanged = before == after;
    assert!(unchanged);
    capture_all(&table, false)?;
    Ok(())
}

#[test]
fn pending_and_failure_payloads_withhold_prepared_all_in_awards() -> TestResult {
    let mut table = table(3)?;
    act(&mut table, Action::AllIn)?;
    act(&mut table, Action::Call)?;
    act(&mut table, Action::Call)?;
    let pending = table.pending_outcome().ok_or("pending")?;
    assert!(
        pending
            .settlement()
            .results()
            .iter()
            .any(|result| result.award() > amount(0))
    );

    for index in 0..=10 {
        let held = snapshot(&table, principal(index))?;
        let pending_json = serde_json::to_value(&held)?;
        assert!(held.last_result.is_none());
        for seat in &held.seats {
            assert_eq!(seat.stack.0, amount(0));
            assert_eq!(seat.hand_commitment.0, amount(100));
        }
        let mut failed = held;
        failed.phase = Phase::PersistenceFailed {};
        failed.settlement = SettlementStatus::Failed {
            hand_id: hand_id(1).into(),
        };
        let failure_json = serde_json::to_value(failed)?;

        assert_eq!(
            support::card_strings(&pending_json),
            support::card_strings(&failure_json)
        );
        assert_eq!(pending_json.get("seats"), failure_json.get("seats"));
        assert_eq!(
            failure_json.get("lastResult"),
            Some(&serde_json::Value::Null)
        );
        println!("failure capture seat={index} payload={failure_json}");
    }
    capture_all(&table, true)?;
    Ok(())
}
