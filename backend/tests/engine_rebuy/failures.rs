use crate::fixtures::*;
use openholdem_backend::engine::{
    chips::{BuyInBounds, ChipConfig, ChipError, CirculatingCap},
    money::ChipAmount,
    nlhe::{
        betting::{Action, ActionRequest},
        state::{HandState, NlheState, RebuyError, StartError},
    },
    types::SeatCount,
};

fn denied(table: &mut NlheState, target: usize, expected: RebuyError) -> TestResult {
    let seats = table.seats().to_vec();
    let principal = player(0, 0)?.participant().player_id();
    let view = table.project_for(principal)?;
    let frozen = table.hand().map(|hand| hand.snapshot().clone());
    let players = table.hand().map(|hand| hand.players().to_vec());
    let pending = table.pending_outcome().cloned();
    let committed = table.committed_outcome().cloned();

    assert_eq!(
        table.rebuy(seat(target)?, amount(100)?).err(),
        Some(expected)
    );

    assert_eq!(table.seats(), seats);
    assert_eq!(table.project_for(principal)?, view);
    assert_eq!(table.hand().map(HandState::snapshot), frozen.as_ref());
    assert_eq!(table.hand().map(HandState::players), players.as_deref());
    assert_eq!(table.pending_outcome(), pending.as_ref());
    assert_eq!(table.committed_outcome(), committed.as_ref());
    Ok(())
}

#[test]
fn vacant_out_of_table_and_nonzero_seats_reject_without_grants() -> TestResult {
    for (target, value, expected) in [
        (4, None, RebuyError::State(StartError::UnknownSeat)),
        (9, None, RebuyError::State(StartError::UnknownSeat)),
        (0, Some(1), RebuyError::NonzeroStack),
        (0, Some(100), RebuyError::NonzeroStack),
    ] {
        let mut table = table(6)?;
        if let Some(value) = value {
            table.set_seat(seat(0)?, Some(player(0, value)?))?;
        }
        denied(&mut table, target, expected)?;
    }
    Ok(())
}

#[test]
fn unresolved_hand_denies_dealt_and_undealt_rebuy_atomically() -> TestResult {
    for settling in [false, true] {
        let mut table = table(6)?;
        for (index, value) in [(0, 100), (2, 100), (5, 0)] {
            table.set_seat(seat(index)?, Some(player(index, value)?))?;
        }
        table.start_hand_with_entropy(HandPreparation::new(hand(1), &[]), &mut entropy())?;
        table.apply_action(
            player(0, 0)?.participant().player_id(),
            ActionRequest::new(Action::AllIn),
        )?;
        if settling {
            table.apply_action(
                player(2, 0)?.participant().player_id(),
                ActionRequest::new(Action::Call),
            )?;
            assert!(table.pending_outcome().is_some());
        }
        for target in [0, 5] {
            denied(
                &mut table,
                target,
                RebuyError::State(StartError::HandInProgress),
            )?;
        }
    }
    Ok(())
}

#[test]
fn invalid_automatic_amounts_reject_without_mutation() -> TestResult {
    for value in [0, 99, 1001] {
        let mut table = table(6)?;
        table.set_seat(seat(0)?, Some(player(0, 0)?))?;
        let before = table.seats().to_vec();

        assert_eq!(
            table.rebuy(seat(0)?, amount(value)?).err(),
            Some(RebuyError::State(StartError::Chips(ChipError::BuyIn)))
        );

        assert_eq!(table.seats(), before);
        assert!(table.hand().is_none());
    }
    Ok(())
}

#[test]
fn configured_circulation_cap_counts_every_seat_and_is_inclusive() -> TestResult {
    for (cap, other, accepted) in [
        (1000, 900, true),
        (1000, 901, false),
        (1_000_000, 999_900, true),
        (1_000_000, 999_901, false),
    ] {
        let config = ChipConfig::automatic(
            BuyInBounds {
                small_blind: amount(10)?,
                big_blind: amount(20)?,
                minimum: amount(100)?,
                starting: amount(100)?,
                maximum: amount(1000)?,
            },
            CirculatingCap::new(cap)?,
        )?;
        let mut table = NlheState::new(SeatCount::new(6)?, config, None);
        table.set_seat(seat(0)?, Some(player(0, 0)?))?;
        table.set_seat(seat(5)?, Some(player(5, other)?))?;
        table.set_availability(seat(5)?, Availability::SittingOut)?;
        if accepted {
            assert!(table.rebuy(seat(0)?, amount(100)?)?.is_none());
            assert_eq!(
                table
                    .seats()
                    .iter()
                    .flatten()
                    .map(|seat| seat.participant().starting_stack().value())
                    .sum::<u64>(),
                cap
            );
        } else {
            denied(
                &mut table,
                0,
                RebuyError::State(StartError::Chips(ChipError::CirculatingLimit)),
            )?;
        }
    }
    Ok(())
}

#[test]
fn repeated_rebuy_cannot_grant_again() -> TestResult {
    let mut table = table(6)?;
    table.set_seat(seat(0)?, Some(player(0, 0)?))?;
    table.rebuy(seat(0)?, ChipAmount::new(100)?)?;

    denied(&mut table, 0, RebuyError::NonzeroStack)
}
