use super::fixtures::*;
use openholdem_backend::engine::{
    chips::{ChangeTable, CirculatingCap, Denominations, Inventory},
    nlhe::{
        seating::{SeatedPlayer, SeatingError},
        state::StartError,
    },
};
use proptest::test_runner::TestCaseError;

#[test]
fn custom_blind_exchange_conserves_exact_numeric_and_inventory_value() -> TestResult {
    let cap = CirculatingCap::new(1_000_000)?;
    let denominations = Denominations::new(&[1, 3, 4])?;
    let solver = ChangeTable::custom(&denominations, cap)?;
    let mut table = table(2)?;
    for index in 0..2 {
        let facts = player(index, 100)?.participant();
        table.set_seat(
            seat(index)?,
            Some(SeatedPlayer::new(
                facts,
                Some(Inventory::new(&denominations, &[0, 0, 25], cap)?),
                Availability::Ready,
            )?),
        )?;
    }

    table.start_hand_with_entropy(HandPreparation::new(hand(1), &[&solver]), &mut entropy())?;

    let current = table.hand().ok_or("missing hand")?;
    for (index, remaining) in [(0, 90), (1, 80)] {
        let player = current.player(seat(index)?)?;
        assert_eq!(player.stack(), amount(remaining)?);
        assert_eq!(
            player.inventory().ok_or("missing inventory")?.value(),
            player.stack()
        );
    }
    assert_eq!(current.total_value()?, amount(200)?);
    assert_eq!(
        current
            .snapshot()
            .participants()
            .iter()
            .map(|player| player.starting_stack().value())
            .sum::<u64>(),
        200
    );
    Ok(())
}

#[test]
fn missing_or_underbounded_solvers_reject_before_any_blind_is_published() -> TestResult {
    let cap = CirculatingCap::new(1000)?;
    let denominations = Denominations::new(&[1, 5])?;
    let inventory = Inventory::new(&denominations, &[0, 20], cap)?;
    let mut table = table(2)?;
    for index in 0..2 {
        table.set_seat(
            seat(index)?,
            Some(SeatedPlayer::new(
                player(index, 100)?.participant(),
                Some(inventory.clone()),
                Availability::Ready,
            )?),
        )?;
    }
    let before = table.seats().to_vec();
    let short_solver = ChangeTable::custom(&denominations, CirculatingCap::new(50)?)?;

    let missing = table.start_hand_with_entropy(HandPreparation::new(hand(1), &[]), &mut entropy());
    let underbounded = table.start_hand_with_entropy(
        HandPreparation::new(hand(1), &[&short_solver]),
        &mut entropy(),
    );

    assert_eq!(missing, Err(StartError::MissingSolver));
    assert!(matches!(underbounded, Err(StartError::Chips(_))));
    assert_eq!(table.seats(), before);
    assert!(table.hand().is_none());
    assert_eq!(
        SeatedPlayer::new(
            player(0, 99)?.participant(),
            Some(inventory),
            Availability::Ready
        ),
        Err(SeatingError::InventoryMismatch)
    );
    Ok(())
}

proptest::proptest! {
    #[test]
    fn blind_posting_conserves_arbitrary_positive_stacks(first in 1u64..=100_000, second in 1u64..=100_000) {
        let mut table = table(2).map_err(|error| TestCaseError::fail(error.to_string()))?;
        for (index, stack) in [(0, first), (1, second)] {
            let seat = seat(index).map_err(|error| TestCaseError::fail(error.to_string()))?;
            let player = player(index, stack).map_err(|error| TestCaseError::fail(error.to_string()))?;
            table.set_seat(seat, Some(player)).map_err(|error| TestCaseError::fail(error.to_string()))?;
        }

        table.start_hand_with_entropy(HandPreparation::new(hand(1), &[]), &mut entropy()).map_err(|error| TestCaseError::fail(error.to_string()))?;

        let current = table.hand().ok_or_else(|| TestCaseError::fail("missing hand"))?;
        proptest::prop_assert_eq!(current.total_value().map_err(|error| TestCaseError::fail(error.to_string()))?.value(), first + second);
        for (index, stack, blind) in [(0, first, 10), (1, second, 20)] {
            let seat = seat(index).map_err(|error| TestCaseError::fail(error.to_string()))?;
            let player = current.player(seat).map_err(|error| TestCaseError::fail(error.to_string()))?;
            proptest::prop_assert_eq!(player.stack().value(), stack - stack.min(blind));
            proptest::prop_assert_eq!(player.committed().value(), stack.min(blind));
            proptest::prop_assert_eq!(player.last_acted_wager(), None);
        }
    }
}
