use super::*;
use openholdem_backend::engine::{
    nlhe::{
        betting::{ActionOpportunity, BettingPhase, DepartureOutcome},
        seating::Availability,
    },
    types::PlayerStatus,
};

#[test]
fn noncurrent_departure_preserves_required_turn_when_three_or_more_are_dealt() -> TestResult {
    for (stacks, current, leaving) in [
        (vec![1000; 3], 1, 0),
        (vec![1000; 4], 1, 0),
        (vec![1000; 4], 1, 2),
    ] {
        let mut table = table(&stacks)?;
        start(&mut table)?;
        let hand = table.hand().ok_or("hand")?;
        let snapshot = hand.snapshot().clone();
        let players = hand.players().to_vec();
        let round = *hand.betting();
        let positions = hand.positions();
        let seats = table.seats().to_vec();

        let outcome = table.depart_hand(principal(leaving), &[])?;

        assert_eq!(
            outcome,
            DepartureOutcome::Folded(ActionOpportunity::Preserved)
        );
        assert_eq!(outcome.opportunity(), ActionOpportunity::Preserved);
        let hand = table.hand().ok_or("hand")?;
        assert_eq!(*hand.betting(), round);
        assert_eq!(hand.betting().phase(), BettingPhase::Acting(seat(current)));
        assert!(
            table
                .legal_actions(principal(current))?
                .call_amount
                .is_some()
        );
        assert_eq!(hand.snapshot(), &snapshot);
        assert_eq!(hand.positions(), positions);
        assert_eq!(table.seats(), seats);
        assert_eq!(hand.deal().board(), []);
        for before in players {
            let after = hand.player(before.seat())?;
            if before.seat() == seat(leaving) {
                assert_eq!(after.status(), PlayerStatus::Folded);
                assert_eq!(after.participant(), before.participant());
                assert_eq!(after.stack(), before.stack());
                assert_eq!(after.inventory(), before.inventory());
                assert_eq!(after.committed(), before.committed());
                assert_eq!(after.street_committed(), before.street_committed());
                assert_eq!(after.last_acted_wager(), before.last_acted_wager());
            } else {
                assert_eq!(after, &before);
            }
        }
        assert!(table.pending_outcome().is_none());
    }
    Ok(())
}

#[test]
fn noncurrent_departure_preserves_big_blind_option_when_no_call_is_owed() -> TestResult {
    let mut table = table(&[1000; 3])?;
    start(&mut table)?;
    act(&mut table, 1, Action::Call)?;
    let round = *table.hand().ok_or("hand")?.betting();

    let outcome = table.depart_hand(principal(0), &[])?;

    assert_eq!(
        outcome,
        DepartureOutcome::Folded(ActionOpportunity::Preserved)
    );
    assert_eq!(*table.hand().ok_or("hand")?.betting(), round);
    assert!(table.legal_actions(principal(2))?.can_check);
    act(&mut table, 2, Action::Check)?;
    assert_eq!(table.hand().ok_or("hand")?.deal().board().len(), 3);
    Ok(())
}

#[test]
fn current_departure_replaces_turn_when_next_player_owes_action() -> TestResult {
    let mut table = table(&[1000; 4])?;
    start(&mut table)?;

    let outcome = table.depart_hand(principal(1), &[])?;

    assert_eq!(
        outcome,
        DepartureOutcome::Folded(ActionOpportunity::Replaced)
    );
    assert_eq!(outcome.opportunity(), ActionOpportunity::Replaced);
    assert_eq!(
        table.hand().ok_or("hand")?.betting().phase(),
        BettingPhase::Acting(seat(2))
    );
    act(&mut table, 2, Action::Check)?;
    Ok(())
}

#[test]
fn folded_departure_is_unchanged_when_betting_continues() -> TestResult {
    let mut table = table(&[1000; 4])?;
    start(&mut table)?;
    act(&mut table, 1, Action::Fold)?;
    let before = observe(&table)?;

    let outcome = table.depart_hand(principal(1), &[])?;

    assert_eq!(outcome, DepartureOutcome::AlreadyFolded);
    assert_eq!(outcome.opportunity(), ActionOpportunity::Preserved);
    assert_eq!(observe(&table)?, before);
    Ok(())
}

#[test]
fn all_in_departure_preserves_eligibility_when_other_players_can_act() -> TestResult {
    let mut table = cumulative()?;
    let before = observe(&table)?;
    let layers =
        openholdem_backend::engine::nlhe::pots::contribution_layers(table.hand().ok_or("hand")?)?;

    let outcome = table.depart_hand(principal(2), &[])?;

    assert_eq!(outcome, DepartureOutcome::AllIn);
    assert_eq!(outcome.opportunity(), ActionOpportunity::Preserved);
    assert_eq!(observe(&table)?, before);
    assert_eq!(
        openholdem_backend::engine::nlhe::pots::contribution_layers(table.hand().ok_or("hand")?)?,
        layers
    );
    Ok(())
}

#[test]
fn undealt_departure_is_unchanged_when_roster_player_waits_for_next_hand() -> TestResult {
    let mut table = table(&[1000; 4])?;
    table.set_availability(seat(3), Availability::Waiting)?;
    start(&mut table)?;
    let before = observe(&table)?;

    let outcome = table.depart_hand(principal(3), &[])?;

    assert_eq!(outcome, DepartureOutcome::Undealt);
    assert_eq!(outcome.opportunity(), ActionOpportunity::Preserved);
    assert_eq!(observe(&table)?, before);
    Ok(())
}

#[test]
fn departure_classifies_known_and_unknown_principals_when_no_hand_exists() -> TestResult {
    let mut table = table(&[1000; 2])?;
    let seats = table.seats().to_vec();

    assert_eq!(
        table.depart_hand(principal(0), &[])?,
        DepartureOutcome::Undealt
    );
    assert_eq!(
        table.depart_hand(principal(9), &[]),
        Err(BettingError::UnknownPlayer)
    );

    assert!(table.hand().is_none());
    assert!(table.pending_outcome().is_none());
    assert_eq!(table.seats(), seats);
    Ok(())
}

#[test]
fn unknown_departure_rejects_atomically_when_hand_is_playing() -> TestResult {
    let mut table = table(&[1000; 3])?;
    start(&mut table)?;
    let before = observe(&table)?;

    let outcome = table.depart_hand(principal(9), &[]);

    assert_eq!(outcome, Err(BettingError::UnknownPlayer));
    assert_eq!(observe(&table)?, before);
    assert!(table.pending_outcome().is_none());
    Ok(())
}
