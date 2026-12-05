//! Deterministic settlement regressions for folded contribution layers.

use super::*;
use openholdem_backend::engine::{nlhe::betting::BettingPhase, outcome::GameOutcome};

#[test]
fn sb_first_folds_award_dead_blinds_to_the_live_uncommitted_player() -> TestResult {
    for choices in [[100_u8, 82], [22, 214]] {
        let mut table = table(&[1, 51, 101])?;
        start(&mut table)?;
        let mut step = 0;
        loop {
            let hand = table.hand().ok_or("hand")?;
            let actor = match hand.betting().phase() {
                BettingPhase::Complete(_) => break,
                BettingPhase::Acting(actor) => actor,
            };
            let actions = table.legal_actions(principal(actor.value()))?;
            let action = match choices.get(step).copied().unwrap_or(0) % 6 {
                4 => Action::Fold,
                _ if actions.can_check => Action::Check,
                _ => Action::Call,
            };
            act(&mut table, actor.value(), action)?;
            step += 1;
            assert!(step < 10);
        }

        let pending = table.pending_outcome().ok_or("pending settlement")?;
        assert_eq!(pending.pots().len(), 1);
        let pot = pending.pots().first().ok_or("main pot")?;
        assert_eq!(pot.amount(), amount(100));
        assert_eq!(pot.eligible(), [principal(0)]);
        for (index, award, refund, end) in [(0, 100, 0, 101), (1, 0, 0, 1), (2, 0, 50, 51)] {
            let result = pending
                .settlement()
                .results()
                .iter()
                .find(|result| result.player_id() == principal(index))
                .ok_or("result")?;
            assert_eq!(
                (result.award(), result.refund(), result.end_stack()),
                (amount(award), amount(refund), amount(end))
            );
        }
    }
    Ok(())
}
