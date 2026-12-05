use super::*;
use openholdem_backend::engine::nlhe::betting::BettingPhase;
use openholdem_backend::engine::types::Street;

#[test]
fn idle_and_unbet_actions_reject_without_mutation() -> TestResult {
    let mut table = table(&[1000, 1000])?;
    let seats = table.seats().to_vec();

    let idle = table.apply_action(principal(0), ActionRequest::new(Action::Fold));

    assert_eq!(idle, Err(BettingError::NoHand));
    assert_eq!(table.legal_actions(principal(0)), Err(BettingError::NoHand));
    assert_eq!(table.seats(), seats);
    start(&mut table)?;
    act(&mut table, 0, Action::Call)?;
    act(&mut table, 1, Action::Check)?;
    let before = observe(&table)?;
    for (action, error) in [
        (Action::Call, BettingError::CallWithoutWager),
        (
            Action::RaiseTo(amount(100)),
            BettingError::RaiseWithoutWager,
        ),
        (Action::BetTo(amount(0)), BettingError::BelowMinimum),
        (Action::BetTo(amount(99)), BettingError::BelowMinimum),
        (Action::BetTo(amount(901)), BettingError::InsufficientStack),
    ] {
        assert_eq!(
            table.apply_action(principal(0), ActionRequest::new(action)),
            Err(error)
        );
        assert_eq!(observe(&table)?, before);
    }
    act(&mut table, 0, Action::BetTo(amount(100)))?;
    assert_eq!(
        table.hand().ok_or("hand")?.player(seat(0))?.stack(),
        amount(800)
    );
    assert_eq!(
        table
            .legal_actions(principal(1))?
            .raise_to
            .ok_or("raise")?
            .minimum(),
        amount(200)
    );
    Ok(())
}

#[test]
fn an_unacted_player_can_raise_a_short_opening_by_a_full_increment() -> TestResult {
    let mut table = table(&[1000, 125, 1000])?;
    start(&mut table)?;
    act(&mut table, 1, Action::Call)?;
    act(&mut table, 2, Action::Check)?;
    act(&mut table, 0, Action::Call)?;
    act(&mut table, 1, Action::BetTo(amount(25)))?;

    act(&mut table, 2, Action::RaiseTo(amount(125)))?;

    let hand = table.hand().ok_or("hand")?;
    assert_eq!(hand.betting().current_wager(), amount(125));
    assert_eq!(hand.betting().last_full_increment(), amount(100));
    assert_eq!(
        table
            .legal_actions(principal(0))?
            .raise_to
            .ok_or("raise")?
            .minimum(),
        amount(225)
    );
    Ok(())
}

#[test]
fn heads_up_has_small_blind_first_on_every_street() -> TestResult {
    let mut table = table(&[1000, 1000])?;
    start(&mut table)?;
    assert_eq!(
        table.hand().ok_or("hand")?.betting().phase(),
        BettingPhase::Acting(seat(0))
    );
    act(&mut table, 0, Action::Call)?;

    act(&mut table, 1, Action::Check)?;

    for street in [Street::Flop, Street::Turn, Street::River] {
        let hand = table.hand().ok_or("hand")?;
        assert_eq!(hand.deal().street(), street);
        assert_eq!(hand.betting().phase(), BettingPhase::Acting(seat(0)));
        act(&mut table, 0, Action::Check)?;
        assert_eq!(
            table.hand().ok_or("hand")?.betting().phase(),
            BettingPhase::Acting(seat(1))
        );
        act(&mut table, 1, Action::Check)?;
    }
    Ok(())
}
