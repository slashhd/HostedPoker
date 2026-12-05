use super::*;
use openholdem_backend::engine::{
    chips::{ChangeTable, CirculatingCap, Denominations, Inventory},
    ids::HandId,
    nlhe::{
        betting::{ActionOpportunity, BettingEnd, BettingPhase, DepartureOutcome},
        pots::{ContributionLayer, contribution_layers},
        seating::{Availability, SeatedPlayer},
        settlement::SettlementError,
        state::HandPreparation,
    },
    outcome::GameOutcome,
    types::PlayerStatus,
};
use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;
use uuid::Uuid;

#[test]
fn heads_up_departure_prepares_uncontested_accounting_when_either_player_leaves() -> TestResult {
    for leaving in 0..2 {
        let mut table = table(&[1000; 2])?;
        start(&mut table)?;
        let snapshot = table.hand().ok_or("hand")?.snapshot().clone();

        let outcome = table.depart_hand(principal(leaving), &[])?;

        assert_eq!(
            outcome,
            DepartureOutcome::Folded(ActionOpportunity::Replaced)
        );
        let hand = table.hand().ok_or("hand")?;
        assert_eq!(
            hand.betting().phase(),
            BettingPhase::Complete(BettingEnd::Uncontested(principal(1 - leaving)))
        );
        assert_eq!(hand.deal().board(), []);
        assert_eq!(hand.snapshot(), &snapshot);
        assert_eq!(hand.total_value()?, amount(2000));
        let pending = table.pending_outcome().ok_or("pending")?;
        assert_eq!(pending.settlement().start(), &snapshot);
        assert_eq!(
            pending.pots().first().ok_or("pot")?.eligible(),
            &[principal(1 - leaving)]
        );
        assert_eq!(pending.players().len(), 2);
    }
    Ok(())
}

#[test]
fn noncurrent_departure_preserves_call_when_nominal_wager_becomes_dry_excess() -> TestResult {
    let mut table = table(&[1000, 1000, 75])?;
    start(&mut table)?;
    let round = *table.hand().ok_or("hand")?.betting();

    // The button leaves while the SB still owes 25 to the all-in BB.
    let outcome = table.depart_hand(principal(0), &[])?;

    assert_eq!(
        outcome,
        DepartureOutcome::Folded(ActionOpportunity::Preserved)
    );
    assert_eq!(*table.hand().ok_or("hand")?.betting(), round);
    let legal = table.legal_actions(principal(1))?;
    assert_eq!(legal.call_amount, Some(amount(25)));
    assert_eq!(legal.raise_to, None);
    act(&mut table, 1, Action::Call)?;
    assert_eq!(table.hand().ok_or("hand")?.deal().board().len(), 5);
    assert!(table.pending_outcome().is_some());
    Ok(())
}

#[test]
fn noncurrent_departure_runs_out_when_current_actor_has_no_contestable_action() -> TestResult {
    let mut table = table(&[1000, 1000, 100])?;
    start(&mut table)?;
    act(&mut table, 1, Action::Call)?;
    act(&mut table, 0, Action::Call)?;
    assert_eq!(
        table.hand().ok_or("hand")?.betting().phase(),
        BettingPhase::Acting(seat(1))
    );

    let outcome = table.depart_hand(principal(0), &[])?;

    assert_eq!(
        outcome,
        DepartureOutcome::Folded(ActionOpportunity::Replaced)
    );
    let hand = table.hand().ok_or("hand")?;
    assert_eq!(
        hand.betting().phase(),
        BettingPhase::Complete(BettingEnd::Showdown)
    );
    assert_eq!(hand.deal().board().len(), 5);
    assert_eq!(hand.player(seat(2))?.status(), PlayerStatus::AllIn);
    let layers = contribution_layers(hand)?;
    let [ContributionLayer::Pot(pot)] = layers.as_slice() else {
        return Err("one pot".into());
    };
    assert_eq!(pot.amount(), amount(300));
    assert_eq!(pot.eligible(), &[principal(1), principal(2)]);
    assert_eq!(
        table.pending_outcome().ok_or("pending")?.pots(),
        std::slice::from_ref(pot)
    );
    Ok(())
}

#[test]
fn departure_preserves_exact_pending_result_when_participants_are_frozen() -> TestResult {
    let mut table = table(&[1000, 1000, 100])?;
    start(&mut table)?;
    act(&mut table, 1, Action::Fold)?;
    act(&mut table, 0, Action::Call)?;
    let before = observe(&table)?;
    let pending = table.pending_outcome().ok_or("pending")?.clone();
    let identity = pending.settlement().identity();

    for (index, expected) in [
        (0, DepartureOutcome::Frozen),
        (1, DepartureOutcome::AlreadyFolded),
        (2, DepartureOutcome::AllIn),
    ] {
        assert_eq!(table.depart_hand(principal(index), &[])?, expected);
        assert_eq!(observe(&table)?, before);
        assert_eq!(table.pending_outcome(), Some(&pending));
        assert_eq!(
            table
                .pending_outcome()
                .ok_or("pending")?
                .settlement()
                .identity(),
            identity
        );
    }
    assert_eq!(
        table.depart_hand(principal(9), &[]),
        Err(BettingError::UnknownPlayer)
    );
    assert_eq!(observe(&table)?, before);
    assert_eq!(table.pending_outcome(), Some(&pending));
    table.commit_outcome(identity)?;
    let committed = observe(&table)?;
    assert_eq!(
        table.depart_hand(principal(0), &[])?,
        DepartureOutcome::Frozen
    );
    assert_eq!(observe(&table)?, committed);
    assert_eq!(table.committed_outcome(), Some(&pending));
    Ok(())
}

#[test]
fn physical_departure_is_atomic_when_terminal_solver_is_missing_or_too_small() -> TestResult {
    let cap = CirculatingCap::new(10_000)?;
    let denominations = Denominations::new(&[1, 3, 4])?;
    let solver = ChangeTable::custom(&denominations, cap)?;
    let undersized = ChangeTable::custom(&denominations, CirculatingCap::new(100)?)?;
    let mut table = table(&[1000; 2])?;
    for index in 0..2 {
        let participant = table
            .seats()
            .get(index)
            .and_then(Option::as_ref)
            .ok_or("seat")?
            .participant();
        table.set_seat(
            seat(index),
            Some(SeatedPlayer::new(
                participant,
                Some(Inventory::new(&denominations, &[0, 0, 250], cap)?),
                Availability::Ready,
            )?),
        )?;
    }
    table.start_hand_with_entropy(
        HandPreparation::new(HandId::from_uuid(Uuid::from_u128(1)), &[&solver]),
        &mut ChaCha20Rng::from_seed([31; 32]),
    )?;
    let before = observe(&table)?;

    let missing = table.depart_hand(principal(1), &[]);
    let failed = table.depart_hand(principal(1), &[&undersized]);

    assert_eq!(
        missing,
        Err(BettingError::Settlement(SettlementError::MissingSolver))
    );
    assert!(matches!(
        failed,
        Err(BettingError::Settlement(SettlementError::Chips(_)))
    ));
    assert_eq!(observe(&table)?, before);
    assert!(table.pending_outcome().is_none());
    assert_eq!(
        table.depart_hand(principal(1), &[&solver])?,
        DepartureOutcome::Folded(ActionOpportunity::Replaced)
    );
    let pending = table.pending_outcome().ok_or("pending")?;
    for player in pending.players() {
        assert_eq!(
            player.inventory().ok_or("inventory")?.value(),
            player.stack()
        );
    }
    assert_eq!(
        pending
            .players()
            .iter()
            .map(|player| player.stack().value())
            .sum::<u64>(),
        2000
    );
    Ok(())
}
