#[path = "../hand_lifecycle/fixtures.rs"]
mod fixtures;

use super::support::snapshot;
use fixtures::*;
use openholdem_backend::engine::nlhe::betting::{Action, ActionRequest};
use openholdem_backend::engine::outcome::GameOutcome;
use serde_json::json;

#[test]
fn blind_roles_are_public_physical_seats_for_both_recipients() -> TestResult {
    for (occupied, stacks, small, big) in [
        (vec![2, 7], vec![100, 100], 2, 7),
        (vec![2, 7], vec![3, 12], 2, 7),
        (vec![1, 4, 8], vec![100, 100, 100], 4, 8),
    ] {
        let mut table = table(10)?;
        for (&index, &stack) in occupied.iter().zip(&stacks) {
            table.set_seat(seat(index)?, Some(player(index, stack)?))?;
        }
        table.start_hand_with_entropy(HandPreparation::new(hand(1), &[]), &mut entropy())?;

        for index in occupied.iter().copied().chain([9]) {
            let recipient = player(index, 100)?.participant().player_id();
            let view = snapshot(&table, recipient)?;

            assert_eq!(
                serde_json::to_value(view.blinds)?,
                json!({"small":small,"big":big})
            );
            assert_eq!(
                view.recipient.own_cards.len(),
                if index == 9 { 0 } else { 2 }
            );
        }
    }
    Ok(())
}

#[test]
fn blind_roles_rotate_with_the_next_dealt_hand_for_both_recipients() -> TestResult {
    let mut table = table(10)?;
    for index in [2, 7] {
        table.set_seat(seat(index)?, Some(player(index, 100)?))?;
    }
    table.start_hand_with_entropy(HandPreparation::new(hand(1), &[]), &mut entropy())?;
    let small = player(2, 100)?.participant().player_id();
    table.apply_action(small, ActionRequest::new(Action::Fold))?;
    let identity = table
        .pending_outcome()
        .ok_or("pending")?
        .settlement()
        .identity();
    table.commit_outcome(identity)?;

    table.start_hand_with_entropy(HandPreparation::new(hand(2), &[]), &mut entropy())?;

    for index in [2, 7] {
        let view = snapshot(&table, player(index, 100)?.participant().player_id())?;
        assert_eq!(view.hand_id.map(|id| id.0), Some(hand(2)));
        assert_eq!(
            serde_json::to_value(view.blinds)?,
            json!({"small":7,"big":2})
        );
    }
    Ok(())
}

#[test]
fn blinds_are_explicit_null_for_every_recipient_without_a_hand() -> TestResult {
    let mut table = table(10)?;
    for index in [2, 7] {
        table.set_seat(seat(index)?, Some(player(index, 100)?))?;
    }

    for index in [2, 7, 9] {
        let view = snapshot(&table, player(index, 100)?.participant().player_id())?;

        assert!(view.hand_id.is_none());
        assert_eq!(
            serde_json::to_value(view)?.get("blinds"),
            Some(&json!(null))
        );
    }
    Ok(())
}
