use super::*;
use openholdem_backend::engine::{
    nlhe::{
        betting::{BettingEnd, BettingPhase},
        seating::Availability,
    },
    types::Street,
};

#[test]
fn three_players_start_at_small_blind_and_reject_button_without_mutation() -> TestResult {
    let mut table = table(&[1000; 3])?;
    start(&mut table)?;
    let before = observe(&table)?;

    assert_eq!(
        table.apply_action(principal(0), ActionRequest::new(Action::Call)),
        Err(BettingError::OutOfTurn)
    );
    assert_eq!(observe(&table)?, before);
    assert_eq!(
        table.legal_actions(principal(1))?.call_amount,
        Some(amount(50))
    );
    act(&mut table, 1, Action::Call)?;
    assert_eq!(
        table.hand().ok_or("hand")?.player(seat(1))?.stack(),
        amount(900)
    );
    let big_blind = table.legal_actions(principal(2))?;
    assert!(big_blind.can_check);
    assert_eq!(
        big_blind.raise_to.ok_or("BB option")?.minimum(),
        amount(200)
    );
    act(&mut table, 2, Action::RaiseTo(amount(200)))?;
    act(&mut table, 0, Action::Call)?;
    assert_eq!(
        table.legal_actions(principal(1))?.call_amount,
        Some(amount(100))
    );
    assert_eq!(table.hand().ok_or("hand")?.deal().street(), Street::Preflop);
    act(&mut table, 1, Action::Call)?;
    assert_eq!(table.hand().ok_or("hand")?.deal().street(), Street::Flop);
    assert_eq!(
        table.hand().ok_or("hand")?.betting().phase(),
        BettingPhase::Acting(seat(1))
    );
    Ok(())
}

#[test]
fn two_through_ten_players_act_clockwise_from_small_blind_on_all_four_streets() -> TestResult {
    for count in 2..=10 {
        let mut table = table(&vec![1000; count])?;
        start(&mut table)?;
        let first = usize::from(count != 2);
        let big_blind = (first + 1) % count;
        for (street, board_count) in [
            (Street::Preflop, 0),
            (Street::Flop, 3),
            (Street::Turn, 4),
            (Street::River, 5),
        ] {
            for offset in 0..count {
                let actor = (first + offset) % count;
                let hand = table.hand().ok_or("hand")?;
                assert_eq!(hand.deal().street(), street, "count={count}, actor={actor}");
                assert_eq!(hand.deal().board().len(), board_count);
                assert_eq!(hand.betting().phase(), BettingPhase::Acting(seat(actor)));
                let action = if street == Street::Preflop && actor != big_blind {
                    Action::Call
                } else {
                    Action::Check
                };
                act(&mut table, actor, action)?;
            }
        }
        let hand = table.hand().ok_or("hand")?;
        assert_eq!(hand.deal().street(), Street::River);
        assert_eq!(
            hand.betting().phase(),
            BettingPhase::Complete(BettingEnd::Showdown)
        );
    }
    Ok(())
}

#[test]
fn all_in_small_blind_is_first_candidate_but_sparse_eligible_seats_act_and_wrap() -> TestResult {
    let mut table = table(&[1000, 1000, 1000, 50, 1000, 0, 1000, 1000, 1000, 1000])?;
    table.set_seat(seat(1), None)?;
    table.set_availability(seat(2), Availability::SittingOut)?;
    table.set_availability(seat(4), Availability::Waiting)?;
    table.set_seat(seat(7), None)?;
    table.set_availability(seat(8), Availability::Waiting)?;
    start(&mut table)?;
    table.set_availability(seat(6), Availability::SittingOut)?;
    table.set_availability(seat(8), Availability::Ready)?;
    let hand = table.hand().ok_or("hand")?;
    assert_eq!(
        hand.players()
            .iter()
            .map(|player| player.seat().value())
            .collect::<Vec<_>>(),
        [0, 3, 6, 9]
    );
    assert_eq!(hand.positions().preflop_first(), seat(3));
    assert_eq!(hand.betting().phase(), BettingPhase::Acting(seat(6)));
    act(&mut table, 6, Action::Check)?;
    act(&mut table, 9, Action::Fold)?;
    act(&mut table, 0, Action::Call)?;

    for street in [Street::Flop, Street::Turn, Street::River] {
        for actor in [6, 0] {
            let hand = table.hand().ok_or("hand")?;
            assert_eq!(hand.positions().postflop_first(), seat(3));
            assert_eq!(hand.deal().street(), street);
            assert_eq!(hand.betting().phase(), BettingPhase::Acting(seat(actor)));
            act(&mut table, actor, Action::Check)?;
        }
    }
    assert_eq!(
        table.hand().ok_or("hand")?.betting().phase(),
        BettingPhase::Complete(BettingEnd::Showdown)
    );
    Ok(())
}

#[test]
fn folded_small_blind_is_skipped_when_each_postflop_street_opens() -> TestResult {
    let mut table = table(&[1000; 3])?;
    start(&mut table)?;
    act(&mut table, 1, Action::Fold)?;
    act(&mut table, 2, Action::Check)?;
    act(&mut table, 0, Action::Call)?;

    for street in [Street::Flop, Street::Turn, Street::River] {
        for actor in [2, 0] {
            let hand = table.hand().ok_or("hand")?;
            assert_eq!(hand.positions().postflop_first(), seat(1));
            assert_eq!(hand.deal().street(), street);
            assert_eq!(hand.betting().phase(), BettingPhase::Acting(seat(actor)));
            act(&mut table, actor, Action::Check)?;
        }
    }
    assert_eq!(
        table.hand().ok_or("hand")?.betting().phase(),
        BettingPhase::Complete(BettingEnd::Showdown)
    );
    Ok(())
}
