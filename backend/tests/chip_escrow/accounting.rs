use crate::{Action, ActionRequest, ChangeTable, GameOutcome, NlheState, TestResult, table};
use openholdem_backend::engine::nlhe::betting::BettingPhase;

fn finish(state: &mut NlheState, solver: &ChangeTable) -> TestResult {
    loop {
        let hand = state.hand().ok_or("hand")?;
        let actor = match hand.betting().phase() {
            BettingPhase::Complete(_) => return Ok(()),
            BettingPhase::Acting(actor) => actor,
        };
        let player = hand.player(actor)?.participant().player_id();
        let legal = state.legal_actions(player)?;
        let action = if legal.all_in_to.is_some() {
            Action::AllIn
        } else if legal.call_amount.is_some() {
            Action::Call
        } else {
            Action::Check
        };
        state.apply_action(player, ActionRequest::new(action).with_solver(solver))?;
    }
}

#[test]
fn physical_side_pots_and_ties_retain_numeric_entitlements() -> TestResult {
    for (counts, seed, pots) in [
        (
            [[1, 0, 0], [2, 0, 0], [3, 0, 0], [4, 0, 0], [5, 0, 0]],
            1173,
            [5, 4, 3, 2],
        ),
        (
            [[0, 1, 0], [0, 2, 0], [0, 3, 0], [0, 4, 0], [0, 5, 0]],
            33,
            [25, 20, 15, 10],
        ),
    ] {
        let (mut physical, solver) = table(&counts, true, seed)?;
        let (mut numeric, _) = table(&counts, false, seed)?;

        finish(&mut physical, &solver)?;
        finish(&mut numeric, &solver)?;

        let physical_outcome = physical.pending_outcome().ok_or("physical")?;
        let numeric_outcome = numeric.pending_outcome().ok_or("numeric")?;
        assert_eq!(
            physical_outcome.settlement().results(),
            numeric_outcome.settlement().results()
        );
        assert_eq!(
            physical_outcome
                .pots()
                .iter()
                .map(|pot| pot.amount().value())
                .collect::<Vec<_>>(),
            pots
        );
        for player in numeric.hand().ok_or("numeric hand")?.players() {
            assert!(player.inventory().is_none());
            assert!(player.contribution_inventory().is_none());
        }
        assert!(
            numeric_outcome
                .players()
                .iter()
                .all(|player| player.inventory().is_none())
        );
        if seed == 33 {
            for result in numeric_outcome.settlement().results() {
                assert_eq!(
                    result.end_stack(),
                    numeric_outcome
                        .settlement()
                        .start()
                        .participant(result.player_id())?
                        .starting_stack()
                );
            }
        }
    }
    Ok(())
}
