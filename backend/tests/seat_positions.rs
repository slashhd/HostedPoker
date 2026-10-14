//! Exhaustive finite physical-seat and moving-button position fixtures.

use openholdem_backend::engine::nlhe::seating::{Positions, SeatIndex, SeatingError};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn subset(count: usize, mask: u16) -> Result<Vec<SeatIndex>, SeatingError> {
    (0..count)
        .filter(|index| mask & (1 << index) != 0)
        .map(SeatIndex::new)
        .collect()
}

fn clockwise(
    active: &[SeatIndex],
    anchor: SeatIndex,
    count: usize,
) -> Result<SeatIndex, SeatingError> {
    (1..=count)
        .map(|step| (anchor.value() + step) % count)
        .find_map(|index| active.iter().copied().find(|seat| seat.value() == index))
        .ok_or(SeatingError::InvalidParticipants)
}

#[test]
fn every_seat_subset_and_prior_anchor_obeys_moving_button_policy() -> TestResult {
    let mut cases = 0;
    for count in 2..=10 {
        let all = subset(count, (1 << count) - 1)?;
        let mut prior = Positions::advance(&all, None)?;
        for _ in 0..count {
            for mask in 0..(1u16 << count) {
                let active = subset(count, mask)?;
                if active.len() < 2 {
                    continue;
                }

                let result = Positions::advance(&active, Some(prior))?;

                let (button, small_blind, big_blind) = if active.len() == 2 {
                    let big_blind = clockwise(&active, prior.big_blind(), count)?;
                    let button = clockwise(&active, big_blind, count)?;
                    (button, button, big_blind)
                } else {
                    let button = clockwise(&active, prior.button(), count)?;
                    let small_blind = clockwise(&active, button, count)?;
                    (button, small_blind, clockwise(&active, small_blind, count)?)
                };
                assert_eq!(
                    (result.button(), result.small_blind(), result.big_blind()),
                    (button, small_blind, big_blind)
                );
                assert_eq!(
                    result.preflop_first(),
                    if active.len() == 2 {
                        button
                    } else {
                        clockwise(&active, big_blind, count)?
                    }
                );
                assert_eq!(result.postflop_first(), clockwise(&active, button, count)?);
                let order = result.dealing_order(&active);
                let mut anchor = button;
                for dealt in order {
                    anchor = clockwise(&active, anchor, count)?;
                    assert_eq!(dealt, anchor);
                }
                cases += 1;
            }
            prior = Positions::advance(&all, Some(prior))?;
        }
    }
    assert_eq!(cases, 17_994);
    Ok(())
}

#[test]
fn every_first_hand_subset_uses_lowest_active_button() -> TestResult {
    for count in 2..=10 {
        for mask in 0..(1u16 << count) {
            let active = subset(count, mask)?;
            if active.len() < 2 {
                continue;
            }

            let result =
                Positions::advance(&active.iter().rev().copied().collect::<Vec<_>>(), None)?;

            let first = *active.first().ok_or("empty fixture")?;
            assert_eq!(result.button(), first);
            assert_eq!(
                result.small_blind(),
                if active.len() == 2 {
                    first
                } else {
                    clockwise(&active, first, count)?
                }
            );
            assert_eq!(
                result.big_blind(),
                clockwise(&active, result.small_blind(), count)?
            );
        }
    }
    Ok(())
}

#[test]
fn malformed_seats_and_position_sets_are_rejected() -> TestResult {
    let first = SeatIndex::new(0)?;
    let second = SeatIndex::new(1)?;

    for invalid in [
        vec![],
        vec![first],
        vec![first, first],
        vec![first, second, first],
    ] {
        assert_eq!(
            Positions::advance(&invalid, None),
            Err(SeatingError::InvalidParticipants)
        );
    }
    assert_eq!(SeatIndex::new(10), Err(SeatingError::InvalidSeat));
    assert_eq!(SeatIndex::new(usize::MAX), Err(SeatingError::InvalidSeat));
    Ok(())
}
