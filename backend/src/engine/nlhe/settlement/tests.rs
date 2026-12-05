use super::*;
use crate::engine::{
    chips::{BuyInBounds, CirculatingCap, Denominations},
    ids::HandId,
    nlhe::{
        betting::{Action, ActionRequest, BettingError, DepartureOutcome},
        seating::{Availability, SeatedPlayer},
        state::{HandPreparation, NlheState, StartError},
        view::ViewPhase,
    },
    participants::Participant,
    types::SeatCount,
};
use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;
use uuid::Uuid;

mod allocation;
mod atomic;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn principal(index: u64) -> PlayerId {
    PlayerId::from_uuid(Uuid::from_u128(100 - u128::from(index)))
}

fn solver() -> TestResult<ChangeTable> {
    Ok(ChangeTable::custom(
        &Denominations::new(&[1, 2, 3])?,
        CirculatingCap::new(1000)?,
    )?)
}

fn table(stacks: &[u64], solver: Option<&ChangeTable>) -> TestResult<NlheState> {
    let cap = CirculatingCap::new(1000)?;
    let config = crate::engine::chips::ChipConfig::automatic(
        BuyInBounds {
            small_blind: ChipAmount::new(1)?,
            big_blind: ChipAmount::new(2)?,
            minimum: ChipAmount::new(2)?,
            starting: ChipAmount::new(20)?,
            maximum: ChipAmount::new(1000)?,
        },
        cap,
    )?;
    let mut table = NlheState::new(SeatCount::new(u32::try_from(stacks.len())?)?, config, None);
    for (index, &value) in stacks.iter().enumerate() {
        let stack = ChipAmount::new(value)?;
        let inventory = solver
            .map(|solver| Inventory::new(solver.denominations(), &solver.counts(stack)?, cap))
            .transpose()?;
        table.set_seat(
            SeatIndex::new(index)?,
            Some(SeatedPlayer::new(
                Participant::new(principal(u64::try_from(index)?), None, stack),
                inventory,
                Availability::Ready,
            )?),
        )?;
    }
    Ok(table)
}

fn start(table: &mut NlheState, solvers: &[&ChangeTable]) -> TestResult {
    table.start_hand_with_entropy(
        HandPreparation::new(HandId::from_uuid(Uuid::from_u128(1)), solvers),
        &mut ChaCha20Rng::seed_from_u64(31),
    )?;
    Ok(())
}

fn finish(table: &mut NlheState, solvers: &[&ChangeTable]) -> TestResult {
    for _ in 0..10_000 {
        if !table.settlement_planning() {
            assert!(table.pending_outcome().is_some());
            return Ok(());
        }
        let prepared = table.advance_settlement(solvers)?;
        assert_eq!(prepared, table.pending_outcome().is_some());
    }
    Err("settlement failed to make bounded progress".into())
}

#[test]
fn sliced_departure_freezes_chips_until_exact_pending_commit() -> TestResult {
    let solver = solver()?;
    let mut table = table(&[20, 20], Some(&solver))?;
    table.enable_sliced_settlement();
    start(&mut table, &[&solver])?;
    let seats = table.seats().to_vec();
    table.depart_hand(principal(1), &[&solver])?;
    let frozen = table.hand().ok_or("hand")?.players().to_vec();
    let snapshot = table.hand().ok_or("hand")?.snapshot().clone();

    assert!(table.settlement_planning());
    assert!(!table.advance_settlement(&[&solver])?);
    assert!(table.pending_outcome().is_none());
    assert_eq!(table.public_phase(), ViewPhase::Settling);
    assert_eq!(
        table.apply_action(principal(0), ActionRequest::new(Action::Check)),
        Err(BettingError::BettingComplete)
    );
    assert_eq!(
        table.depart_hand(principal(0), &[])?,
        DepartureOutcome::Frozen
    );
    assert_eq!(
        table.set_seat(SeatIndex::new(0)?, None),
        Err(StartError::ParticipantLocked)
    );
    assert_eq!(
        table.start_hand(HandPreparation::new(
            HandId::from_uuid(Uuid::from_u128(2)),
            &[]
        )),
        Err(StartError::HandInProgress)
    );
    assert_eq!(table.hand().ok_or("hand")?.players(), frozen);
    assert_eq!(table.seats(), seats);
    finish(&mut table, &[&solver])?;
    let pending = table.pending_outcome().ok_or("pending")?.clone();
    assert_eq!(pending.settlement().start(), &snapshot);
    assert_eq!(
        pending
            .players()
            .iter()
            .map(|player| player.stack().value())
            .collect::<Vec<_>>(),
        [21, 19]
    );
    assert_eq!(table.hand().ok_or("hand")?.players(), frozen);
    assert!(!table.advance_settlement(&[&solver])?);
    table.commit_outcome(pending.settlement().identity())?;
    assert_eq!(table.committed_outcome(), Some(&pending));
    for player in table.hand().ok_or("hand")?.players() {
        assert_eq!(player.committed(), ChipAmount::ZERO);
        assert_eq!(
            player.contribution_inventory().ok_or("escrow")?.value(),
            ChipAmount::ZERO
        );
        assert_eq!(
            player.inventory().ok_or("inventory")?.value(),
            player.stack()
        );
    }
    Ok(())
}

#[test]
fn numeric_and_physical_terminal_paths_keep_the_same_accounting() -> TestResult {
    let solver = solver()?;
    for sliced in [false, true] {
        for stacks in [[1, 2], [4, 3]] {
            let mut numeric = table(&stacks, None)?;
            let mut physical = table(&stacks, Some(&solver))?;
            if sliced {
                numeric.enable_sliced_settlement();
                physical.enable_sliced_settlement();
            }
            start(&mut numeric, &[])?;
            start(&mut physical, &[&solver])?;
            if stacks == [4, 3] {
                for index in 0..2 {
                    numeric.apply_action(principal(index), ActionRequest::new(Action::AllIn))?;
                    physical.apply_action(
                        principal(index),
                        ActionRequest::new(Action::AllIn).with_solver(&solver),
                    )?;
                }
            }
            assert!(!numeric.settlement_planning());
            if !sliced {
                assert!(physical.pending_outcome().is_some());
            }
            finish(&mut physical, &[&solver])?;
            let numeric = numeric.pending_outcome().ok_or("numeric pending")?;
            let physical = physical.pending_outcome().ok_or("physical pending")?;
            assert_eq!(physical.settlement(), numeric.settlement());
            for player in physical.players() {
                assert_eq!(
                    player.inventory().ok_or("inventory")?.value(),
                    player.stack()
                );
            }
        }
    }
    Ok(())
}
