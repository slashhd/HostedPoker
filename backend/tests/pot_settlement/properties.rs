use super::*;
use openholdem_backend::engine::{
    nlhe::{
        betting::{ActionRequest, BettingPhase},
        evaluator::evaluate_seven,
        settlement::PreparedOutcome,
        state::HandState,
    },
    types::PlayerStatus,
};
use proptest::{prelude::*, test_runner::FileFailurePersistence};

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/pot_settlement/properties.regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn generated_all_ins_and_folds_conserve_exact_awards_and_frozen_participants(
        stacks in prop::collection::vec(1u64..1000, 2..11),
        choices in prop::collection::vec(any::<bool>(), 0..10),
        seed in any::<u64>(),
    ) {
        verify_generated_hand(&stacks, choices, seed)
            .map_err(|error| proptest::test_runner::TestCaseError::fail(error.to_string()))?;
    }
}

fn verify_generated_hand(stacks: &[u64], choices: Vec<bool>, seed: u64) -> TestResult {
    let mut table = table(stacks)?;
    start(&mut table, seed)?;
    let snapshot = table.hand().ok_or("hand")?.snapshot().clone();
    for fold in choices {
        let hand = table.hand().ok_or("hand")?;
        let actor = match hand.betting().phase() {
            BettingPhase::Complete(_) => break,
            BettingPhase::Acting(actor) => actor,
        };
        let player = hand.player(actor)?.participant().player_id();
        let legal = table.legal_actions(player)?;
        let action = if fold {
            Action::Fold
        } else if legal.all_in_to.is_some() {
            Action::AllIn
        } else if legal.call_amount.is_some() {
            Action::Call
        } else {
            Action::Check
        };
        table.apply_action(player, ActionRequest::new(action))?;
    }

    shove_to_end(&mut table)?;

    let pending = table.pending_outcome().ok_or("pending")?.clone();
    let results = pending.settlement().results();
    let hand = table.hand().ok_or("hand")?;
    assert_eq!(pending.settlement().start(), &snapshot);
    assert_eq!(results.len(), stacks.len());
    assert_eq!(
        results
            .iter()
            .map(|result| result.end_stack().value())
            .sum::<u64>(),
        stacks.iter().sum::<u64>()
    );
    assert_eq!(
        results
            .iter()
            .map(|result| result.award().value() + result.refund().value())
            .sum::<u64>(),
        hand.players()
            .iter()
            .map(|player| player.committed().value())
            .sum::<u64>()
    );
    for player in hand.players() {
        let result = results
            .iter()
            .find(|result| result.player_id() == player.participant().player_id())
            .ok_or("result")?;
        assert_eq!(
            result.end_stack().value(),
            player.stack().value() + result.award().value() + result.refund().value()
        );
        if player.status() == PlayerStatus::Folded {
            assert_eq!(result.award(), amount(0));
            assert!(!result.showdown_played());
        }
        let other_max = hand
            .players()
            .iter()
            .filter(|other| other.seat() != player.seat())
            .map(|other| other.committed().value())
            .max()
            .ok_or("others")?;
        let expected_refund =
            player.committed().value() - other_max.min(player.committed().value());
        assert_eq!(result.refund().value(), expected_refund);
    }
    verify_ranked_winners(hand, &pending)?;
    let identity = pending.settlement().identity();
    table.commit_outcome(identity)?;
    assert_eq!(table.committed_outcome(), Some(&pending));
    assert_eq!(
        table.hand().ok_or("hand")?.total_value()?.value(),
        stacks.iter().sum::<u64>()
    );
    assert_eq!(
        table.commit_outcome(identity),
        Err(EngineError::OutcomeNotPending)
    );
    Ok(())
}

fn verify_ranked_winners(hand: &HandState, pending: &PreparedOutcome) -> TestResult {
    let results = pending.settlement().results();
    if let [one, two, three, four, five] = hand.deal().board() {
        let ranks = hand
            .players()
            .iter()
            .map(|player| {
                let [first, second] = *hand.deal().hole_cards(player.seat()).ok_or("cards")?;
                Ok((
                    player.participant().player_id(),
                    evaluate_seven(&[first, second, *one, *two, *three, *four, *five])?,
                ))
            })
            .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
        for pot in pending.pots() {
            let best = ranks
                .iter()
                .filter(|(identity, _)| pot.eligible().contains(identity))
                .map(|(_, rank)| *rank)
                .max()
                .ok_or("winner")?;
            for (identity, rank) in &ranks {
                if pot.eligible().contains(identity) && *rank == best {
                    assert!(
                        results
                            .iter()
                            .any(|result| result.player_id() == *identity && result.won())
                    );
                }
            }
        }
    }
    Ok(())
}
