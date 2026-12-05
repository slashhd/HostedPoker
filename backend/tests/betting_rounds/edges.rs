use super::*;
use openholdem_backend::engine::{
    nlhe::betting::{BettingEnd, BettingPhase},
    types::{PlayerStatus, Street},
};

#[test]
fn big_blind_keeps_option_and_streets_reset_only_street_commitments() -> TestResult {
    let mut table = table(&[1000, 1000, 1000])?;
    start(&mut table)?;
    act(&mut table, 1, Action::Call)?;

    let actions = table.legal_actions(principal(2))?;

    assert!(actions.can_check);
    assert_eq!(actions.raise_to.ok_or("BB option")?.minimum(), amount(200));
    assert_eq!(table.hand().ok_or("hand")?.deal().street(), Street::Preflop);
    act(&mut table, 2, Action::Check)?;
    act(&mut table, 0, Action::Call)?;
    let hand = table.hand().ok_or("hand")?;
    assert_eq!(hand.deal().street(), Street::Flop);
    assert_eq!(hand.betting().phase(), BettingPhase::Acting(seat(1)));
    for player in hand.players() {
        assert_eq!(player.committed(), amount(100));
        assert_eq!(player.street_committed(), amount(0));
        assert_eq!(player.last_acted_wager(), None);
    }
    for _ in 0..3 {
        for index in [1, 2, 0] {
            act(&mut table, index, Action::Check)?;
        }
    }
    assert_eq!(
        table.hand().ok_or("hand")?.betting().phase(),
        BettingPhase::Complete(BettingEnd::Showdown)
    );
    assert_eq!(table.hand().ok_or("hand")?.total_value()?, amount(3000));
    Ok(())
}

#[test]
fn targets_are_total_street_values_and_full_raise_changes_increment() -> TestResult {
    let mut table = table(&[1000, 1000, 1000])?;
    start(&mut table)?;
    act(&mut table, 1, Action::Call)?;
    act(&mut table, 2, Action::Check)?;

    act(&mut table, 0, Action::RaiseTo(amount(350)))?;

    let hand = table.hand().ok_or("hand")?;
    assert_eq!(hand.player(seat(0))?.stack(), amount(650));
    assert_eq!(hand.betting().last_full_increment(), amount(250));
    assert_eq!(
        table
            .legal_actions(principal(1))?
            .raise_to
            .ok_or("raise")?
            .minimum(),
        amount(600)
    );
    act(&mut table, 1, Action::RaiseTo(amount(600)))?;
    assert_eq!(
        table.hand().ok_or("hand")?.player(seat(1))?.stack(),
        amount(400)
    );
    assert_eq!(
        table
            .hand()
            .ok_or("hand")?
            .player(seat(1))?
            .street_committed(),
        amount(600)
    );
    Ok(())
}

#[test]
fn short_opening_all_in_cannot_be_completed_or_reopen_a_checker() -> TestResult {
    let mut table = table(&[1000, 1000, 125, 1000])?;
    start(&mut table)?;
    act(&mut table, 1, Action::Call)?;
    act(&mut table, 2, Action::Check)?;
    for index in [3, 0] {
        act(&mut table, index, Action::Call)?;
    }
    act(&mut table, 1, Action::Check)?;
    act(&mut table, 2, Action::AllIn)?;
    let before = observe(&table)?;

    let completion = table.apply_action(
        principal(3),
        ActionRequest::new(Action::RaiseTo(amount(100))),
    );

    assert_eq!(completion, Err(BettingError::BelowMinimum));
    assert_eq!(observe(&table)?, before);
    assert_eq!(
        table
            .legal_actions(principal(3))?
            .raise_to
            .ok_or("raise")?
            .minimum(),
        amount(125)
    );
    act(&mut table, 3, Action::Call)?;
    act(&mut table, 0, Action::Call)?;
    assert_eq!(table.legal_actions(principal(1))?.raise_to, None);
    act(&mut table, 1, Action::Call)?;
    assert_eq!(table.hand().ok_or("hand")?.deal().street(), Street::Turn);
    Ok(())
}

#[test]
fn outstanding_short_call_precedes_runout_and_dry_side_pot_is_rejected() -> TestResult {
    let mut table = table(&[1000, 300, 175])?;
    start(&mut table)?;
    act(&mut table, 1, Action::Call)?;
    act(&mut table, 2, Action::Check)?;
    act(&mut table, 0, Action::RaiseTo(amount(300)))?;
    act(&mut table, 1, Action::AllIn)?;
    assert_eq!(table.hand().ok_or("hand")?.deal().board().len(), 0);
    assert_eq!(
        table.legal_actions(principal(2))?.call_amount,
        Some(amount(75))
    );

    act(&mut table, 2, Action::Call)?;

    let hand = table.hand().ok_or("hand")?;
    assert_eq!(hand.deal().board().len(), 5);
    assert_eq!(
        hand.betting().phase(),
        BettingPhase::Complete(BettingEnd::Showdown)
    );
    assert_eq!(hand.player(seat(2))?.committed(), amount(175));
    assert_eq!(hand.player(seat(2))?.status(), PlayerStatus::AllIn);
    assert_eq!(hand.player(seat(0))?.stack(), amount(700));
    assert_eq!(hand.total_value()?, amount(1475));

    let mut dry = super::table(&[1000, 300])?;
    start(&mut dry)?;
    act(&mut dry, 0, Action::Call)?;
    act(&mut dry, 1, Action::AllIn)?;
    let before = observe(&dry)?;
    assert_eq!(
        dry.apply_action(principal(0), ActionRequest::new(Action::AllIn)),
        Err(BettingError::DrySidePot)
    );
    assert_eq!(observe(&dry)?, before);
    act(&mut dry, 0, Action::Call)?;
    assert_eq!(
        dry.hand().ok_or("hand")?.player(seat(0))?.stack(),
        amount(700)
    );
    Ok(())
}

#[test]
fn short_blinds_keep_nominal_call_when_contested_but_not_a_dry_excess() -> TestResult {
    for (stacks, expected) in [(vec![1000, 1000, 25], 100), (vec![1000, 25, 25], 25)] {
        let mut table = table(&stacks)?;
        start(&mut table)?;
        if table.hand().ok_or("hand")?.betting().phase() == BettingPhase::Acting(seat(1)) {
            act(&mut table, 1, Action::Call)?;
        }

        let actions = table.legal_actions(principal(0))?;

        assert_eq!(actions.call_amount, Some(amount(expected)));
    }
    let mut table = table(&[10, 20])?;
    start(&mut table)?;
    let hand = table.hand().ok_or("hand")?;
    assert_eq!(hand.deal().board().len(), 5);
    assert_eq!(hand.total_value()?, amount(30));
    assert_eq!(
        hand.betting().phase(),
        BettingPhase::Complete(BettingEnd::Showdown)
    );
    Ok(())
}

#[test]
fn folded_and_all_in_players_are_skipped_and_fold_win_never_runs_out() -> TestResult {
    let mut table = table(&[1000, 1000, 100, 1000])?;
    start(&mut table)?;
    act(&mut table, 1, Action::Call)?;
    act(&mut table, 3, Action::Fold)?;
    act(&mut table, 0, Action::Call)?;
    assert_eq!(
        table.hand().ok_or("hand")?.betting().phase(),
        BettingPhase::Acting(seat(1))
    );

    act(&mut table, 1, Action::Fold)?;

    assert_eq!(table.hand().ok_or("hand")?.deal().board().len(), 5);
    let mut heads_up = super::table(&[1000, 1000])?;
    start(&mut heads_up)?;
    act(&mut heads_up, 0, Action::Fold)?;
    let hand = heads_up.hand().ok_or("hand")?;
    assert_eq!(
        hand.betting().phase(),
        BettingPhase::Complete(BettingEnd::Uncontested(principal(1)))
    );
    assert_eq!(hand.deal().board(), []);
    assert_eq!(hand.player(seat(1))?.stack(), amount(900));
    assert_eq!(hand.player(seat(0))?.committed(), amount(50));
    Ok(())
}
