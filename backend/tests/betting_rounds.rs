//! Per-player reopening and transactional rejection through the public engine seam.

#[path = "betting_rounds/action_order.rs"]
mod action_order;
mod betting_support;
#[path = "betting_rounds/boundaries.rs"]
mod boundaries;
#[path = "betting_rounds/dead_contribution_layers.rs"]
mod dead_contribution_layers;
#[path = "betting_rounds/departure.rs"]
mod departure;
#[path = "betting_rounds/departure_accounting.rs"]
mod departure_accounting;
#[path = "betting_rounds/departure_terminal.rs"]
mod departure_terminal;
#[path = "betting_rounds/edges.rs"]
mod edges;
#[path = "betting_rounds/inventory.rs"]
mod inventory;
#[path = "betting_rounds/properties.rs"]
mod properties;

use betting_support::*;
use openholdem_backend::engine::nlhe::betting::{Action, ActionRequest, BettingError};

#[test]
fn cumulative_short_all_ins_reopen_per_player_and_preserve_minimum() -> TestResult {
    let mut table = cumulative()?;

    let hand = table.hand().ok_or("hand")?;
    assert_eq!(hand.betting().current_wager(), amount(200));
    assert_eq!(hand.player(seat(1))?.last_acted_wager(), Some(amount(100)));
    assert_eq!(hand.player(seat(3))?.last_acted_wager(), Some(amount(125)));

    let actions = table.legal_actions(principal(1))?;

    assert_eq!(
        actions.raise_to.ok_or("A must be able to raise")?.minimum(),
        amount(300)
    );
    assert_eq!(
        table.hand().ok_or("hand")?.betting().last_full_increment(),
        amount(100)
    );
    act(&mut table, 1, Action::Call)?;
    let actions = table.legal_actions(principal(3))?;
    assert_eq!(actions.call_amount, Some(amount(75)));
    assert_eq!(actions.raise_to, None);
    assert_eq!(actions.all_in_to, None);
    let before = observe(&table)?;
    assert_eq!(
        table.apply_action(
            principal(3),
            ActionRequest::new(Action::RaiseTo(amount(300)))
        ),
        Err(BettingError::RaiseClosed)
    );
    assert_eq!(observe(&table)?, before);
    let mut raising = cumulative()?;
    act(&mut raising, 1, Action::RaiseTo(amount(300)))?;
    assert_eq!(
        raising
            .legal_actions(principal(3))?
            .raise_to
            .ok_or("full raise reopens C")?
            .minimum(),
        amount(400)
    );
    Ok(())
}

#[test]
fn illegal_actions_leave_state_and_chips_unchanged() -> TestResult {
    let mut table = table(&[1000, 1000])?;
    start(&mut table)?;
    let before = observe(&table)?;
    let cases = [
        (principal(1), Action::Call, BettingError::OutOfTurn),
        (principal(9), Action::Fold, BettingError::UnknownPlayer),
        (principal(0), Action::Check, BettingError::CheckFacingWager),
        (
            principal(0),
            Action::BetTo(amount(200)),
            BettingError::BetFacingWager,
        ),
        (
            principal(0),
            Action::RaiseTo(amount(199)),
            BettingError::BelowMinimum,
        ),
        (
            principal(0),
            Action::RaiseTo(amount(100)),
            BettingError::BelowMinimum,
        ),
        (
            principal(0),
            Action::RaiseTo(amount(1001)),
            BettingError::InsufficientStack,
        ),
    ];

    for (principal, action, expected) in cases {
        assert_eq!(
            table.apply_action(principal, ActionRequest::new(action)),
            Err(expected)
        );
        assert_eq!(observe(&table)?, before);
    }

    assert_eq!(
        table.apply_action(
            principal(0),
            ActionRequest::new(Action::Call).with_selection(&[])
        ),
        Err(BettingError::Chips(
            openholdem_backend::engine::chips::ChipError::NumericSelection
        ))
    );
    assert_eq!(observe(&table)?, before);
    act(&mut table, 0, Action::AllIn)?;
    act(&mut table, 1, Action::Call)?;
    let finished = observe(&table)?;
    assert_eq!(
        table.apply_action(principal(0), ActionRequest::new(Action::Fold)),
        Err(BettingError::BettingComplete)
    );
    assert_eq!(observe(&table)?, finished);
    Ok(())
}
