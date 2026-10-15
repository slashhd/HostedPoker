use super::*;
use openholdem_backend::engine::money::ChipAmount;
use openholdem_backend::engine::nlhe::betting::{BettingEnd, BettingPhase};
use proptest::{
    prelude::*,
    test_runner::{FileFailurePersistence, TestCaseError},
};

fn sequence(stacks: &[u64], choices: &[u8]) -> TestResult {
    let mut table = table(stacks)?;
    start(&mut table)?;
    let total = amount(stacks.iter().sum());
    let mut steps = 0;
    loop {
        let hand = table.hand().ok_or("hand")?;
        assert_eq!(hand.total_value()?, total);
        for player in hand.players() {
            assert_eq!(
                player.stack().checked_add(player.committed())?,
                player.participant().starting_stack()
            );
        }
        let actor = match hand.betting().phase() {
            BettingPhase::Complete(end) => {
                match end {
                    BettingEnd::Showdown => assert_eq!(hand.deal().board().len(), 5),
                    BettingEnd::Uncontested(winner) => assert!(
                        hand.players()
                            .iter()
                            .any(|player| player.participant().player_id() == winner)
                    ),
                }
                break;
            }
            BettingPhase::Acting(actor) => actor,
        };
        let principal = principal(actor.value());
        let actions = table.legal_actions(principal)?;
        let before = observe(&table)?;
        assert!(
            table
                .apply_action(
                    principal,
                    ActionRequest::new(Action::RaiseTo(ChipAmount::MAX))
                )
                .is_err()
        );
        assert_eq!(observe(&table)?, before);
        let choice = choices.get(steps).copied().unwrap_or(0);
        let action = match choice % 6 {
            1 if actions.all_in_to.is_some() => Action::AllIn,
            2 if actions.bet_to.is_some() => Action::BetTo(actions.bet_to.ok_or("bet")?.minimum()),
            3 if actions.raise_to.is_some() => {
                Action::RaiseTo(actions.raise_to.ok_or("raise")?.minimum())
            }
            4 => Action::Fold,
            _ if actions.can_check => Action::Check,
            _ => Action::Call,
        };
        table.apply_action(principal, ActionRequest::new(action))?;
        steps += 1;
        assert!(steps < 200, "legal sequence failed to terminate");
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn generated_actions_conserve_value_reject_atomically_and_terminate(
        stacks in prop::collection::vec(1u64..=10_000, 2..=10),
        choices in prop::collection::vec(any::<u8>(), 0..100),
    ) {
        sequence(&stacks, &choices).map_err(|error| TestCaseError::fail(error.to_string()))?;
    }
}
