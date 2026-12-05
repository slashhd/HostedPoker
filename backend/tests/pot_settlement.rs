//! Exact accounting and durable-approval gates through legal poker progression.

#[path = "pot_settlement/support.rs"]
mod support;

#[path = "pot_settlement/edges.rs"]
mod edges;
#[path = "pot_settlement/inventory.rs"]
mod inventory;
#[path = "pot_settlement/properties.rs"]
mod properties;

use openholdem_backend::engine::{
    errors::EngineError,
    nlhe::{betting::Action, state::HandPreparation},
    outcome::{GameOutcome, OutcomeIdentity, PayloadHash},
};
use support::*;

#[test]
fn side_pots_refunds_and_odd_chips_conserve_every_unit() -> TestResult {
    let mut table = table(&[1, 2, 3, 4, 5])?;
    start(&mut table, 1173)?;

    shove_to_end(&mut table)?;

    let pending = table.pending_outcome().ok_or("pending")?;
    assert_eq!(
        pending
            .pots()
            .iter()
            .map(|pot| pot.amount().value())
            .collect::<Vec<_>>(),
        [5, 4, 3, 2]
    );
    let outcome = pending.settlement();
    assert_eq!(
        outcome
            .results()
            .iter()
            .map(|result| result.end_stack().value())
            .sum::<u64>(),
        15
    );
    assert_eq!(
        outcome
            .results()
            .iter()
            .map(|result| result.award().value())
            .sum::<u64>(),
        14
    );
    let excess = outcome
        .results()
        .iter()
        .find(|result| result.player_id() == principal(4))
        .ok_or("excess")?;
    assert_eq!(excess.refund(), amount(1));
    assert_eq!(excess.award(), amount(6));
    assert_eq!(
        outcome
            .results()
            .iter()
            .find(|result| result.player_id() == principal(3))
            .ok_or("odd recipient")?
            .award(),
        amount(8)
    );
    assert!(table.committed_outcome().is_none());
    assert!(
        table
            .hand()
            .ok_or("hand")?
            .players()
            .iter()
            .all(|player| player.stack() == amount(0))
    );
    let identity = outcome.identity();
    let frozen = pending.clone();
    table.commit_outcome(identity)?;
    assert_eq!(table.committed_outcome(), Some(&frozen));
    assert!(table.pending_outcome().is_none());
    assert_eq!(table.hand().ok_or("hand")?.total_value()?, amount(15));
    Ok(())
}

#[test]
fn folded_winners_and_duplicate_or_unconfirmed_awards_are_rejected() -> TestResult {
    let mut table = table(&[100, 100, 100])?;
    start(&mut table, 31)?;
    let receipt = OutcomeIdentity::new(hand_id(1), PayloadHash::from_bytes([0; 32]));
    assert_eq!(
        table.commit_outcome(receipt),
        Err(EngineError::OutcomeNotPending)
    );
    act(&mut table, 1, Action::Fold)?;
    act(&mut table, 2, Action::Check)?;
    act(&mut table, 0, Action::Fold)?;

    let pending = table.pending_outcome().ok_or("pending")?.clone();
    let outcome = pending.settlement();
    for index in [0, 1] {
        let result = outcome
            .results()
            .iter()
            .find(|result| result.player_id() == principal(index))
            .ok_or("result")?;
        assert!(!result.won());
        assert!(!result.showdown_played());
    }
    let winner = outcome
        .results()
        .iter()
        .find(|result| result.player_id() == principal(2))
        .ok_or("winner")?;
    assert_eq!(
        (winner.award(), winner.refund(), winner.end_stack()),
        (amount(2), amount(1), amount(101))
    );
    assert!(table.committed_outcome().is_none());
    assert_eq!(
        table.commit_outcome(receipt),
        Err(EngineError::OutcomeIdentityMismatch)
    );
    assert_eq!(table.pending_outcome(), Some(&pending));
    assert!(
        table
            .start_hand(HandPreparation::new(hand_id(2), &[]))
            .is_err()
    );
    let identity = outcome.identity();
    table.commit_outcome(identity)?;
    let balances = table.seats().to_vec();
    assert_eq!(
        table.commit_outcome(identity),
        Err(EngineError::OutcomeNotPending)
    );
    assert_eq!(table.seats(), balances);
    assert_eq!(table.committed_outcome(), Some(&pending));
    Ok(())
}
