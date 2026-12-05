use super::*;
use openholdem_backend::engine::{
    chips::{ChangeTable, CirculatingCap, Denominations, Inventory},
    nlhe::{
        betting::{ActionRequest, BettingError},
        seating::{Availability, SeatedPlayer},
        settlement::SettlementError,
        state::{NlheState, StartError},
    },
    participants::Participant,
};
use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;

fn physical(table: &mut NlheState, solvers: &[&ChangeTable]) -> TestResult {
    for (index, solver) in solvers.iter().enumerate() {
        let facts = table
            .seats()
            .get(index)
            .and_then(Option::as_ref)
            .ok_or("seat")?
            .participant();
        let inventory = Inventory::new(
            solver.denominations(),
            &solver.counts(facts.starting_stack())?,
            CirculatingCap::new(1000)?,
        )?;
        table.set_seat(
            seat(index),
            Some(SeatedPlayer::new(
                facts,
                Some(inventory),
                Availability::Ready,
            )?),
        )?;
    }
    Ok(())
}

#[test]
fn terminal_payment_and_runout_roll_back_when_any_inventory_cannot_be_prepared() -> TestResult {
    let full = ChangeTable::custom(&Denominations::new(&[1, 3, 4])?, CirculatingCap::new(1000)?)?;
    let mut table = table(&[100, 120])?;
    physical(&mut table, &[&full, &full])?;
    table.start_hand_with_entropy(
        HandPreparation::new(hand_id(1), &[&full]),
        &mut ChaCha20Rng::seed_from_u64(31),
    )?;
    table.apply_action(
        principal(0),
        ActionRequest::new(Action::AllIn).with_solver(&full),
    )?;
    table.set_availability(seat(0), Availability::SittingOut)?;
    table.set_seat(
        seat(5),
        Some(SeatedPlayer::new(
            Participant::new(principal(5), None, amount(123)),
            None,
            Availability::Waiting,
        )?),
    )?;
    let snapshot = table.hand().ok_or("hand")?.snapshot().clone();
    let before = observe(&table)?;

    let small = ChangeTable::custom(full.denominations(), CirculatingCap::new(1)?)?;
    assert!(matches!(
        table.apply_action(
            principal(1),
            ActionRequest::new(Action::Call)
                .with_solver(&full)
                .with_settlement_solvers(&[&small])
        ),
        Err(BettingError::Settlement(SettlementError::Chips(_)))
    ));
    let unchanged = observe(&table)? == before;
    assert!(unchanged);
    assert!(table.pending_outcome().is_none());
    table.apply_action(
        principal(1),
        ActionRequest::new(Action::Call).with_solver(&full),
    )?;
    let pending = table.pending_outcome().ok_or("pending")?.clone();
    assert_eq!(pending.settlement().start(), &snapshot);
    for player in pending.players() {
        let inventory = player.inventory().ok_or("inventory")?;
        assert_eq!(inventory.value(), player.stack());
        assert_eq!(inventory.denominations(), full.denominations());
    }
    assert!(
        table
            .hand()
            .ok_or("hand")?
            .players()
            .iter()
            .all(|player| player.committed() == amount(100))
    );
    table.commit_outcome(pending.settlement().identity())?;
    assert_eq!(table.committed_outcome(), Some(&pending));
    for player in table.hand().ok_or("hand")?.players() {
        assert_eq!(
            player.inventory().ok_or("inventory")?.value(),
            player.stack()
        );
        assert_eq!(player.committed(), amount(0));
    }
    Ok(())
}

#[test]
fn blind_only_terminal_preparation_failure_preserves_idle_roster() -> TestResult {
    let full = ChangeTable::custom(&Denominations::new(&[1, 3, 4])?, CirculatingCap::new(1000)?)?;
    let small = ChangeTable::custom(full.denominations(), CirculatingCap::new(1)?)?;
    let mut table = table(&[1, 2])?;
    physical(&mut table, &[&full, &full])?;
    let seats = table.seats().to_vec();

    let rejected = table.start_hand_with_entropy(
        HandPreparation::new(hand_id(1), &[&small]),
        &mut ChaCha20Rng::seed_from_u64(31),
    );

    assert!(matches!(
        rejected,
        Err(StartError::Settlement(SettlementError::Chips(_)))
    ));
    assert_eq!(table.seats(), seats);
    assert!(table.hand().is_none());
    assert!(table.pending_outcome().is_none());
    table.start_hand_with_entropy(
        HandPreparation::new(hand_id(1), &[&full]),
        &mut ChaCha20Rng::seed_from_u64(31),
    )?;
    let pending = table.pending_outcome().ok_or("pending")?;
    assert_eq!(
        pending
            .players()
            .iter()
            .map(|player| player.stack().value())
            .sum::<u64>(),
        3
    );
    assert_eq!(
        pending
            .settlement()
            .results()
            .iter()
            .map(|result| result.refund().value())
            .sum::<u64>(),
        1
    );
    Ok(())
}
