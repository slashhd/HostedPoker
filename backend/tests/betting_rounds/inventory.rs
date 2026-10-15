use super::*;
use openholdem_backend::engine::{
    chips::{ChangeTable, CirculatingCap, Denominations, Inventory},
    ids::HandId,
    nlhe::{
        seating::{Availability, SeatedPlayer},
        state::HandPreparation,
    },
};
use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;
use uuid::Uuid;

#[test]
fn physical_payments_reject_atomically_and_exchange_exact_value() -> TestResult {
    let cap = CirculatingCap::new(10_000)?;
    let denominations = Denominations::new(&[1, 3, 4])?;
    let solver = ChangeTable::custom(&denominations, cap)?;
    let mut table = table(&[1000, 1000])?;
    for index in 0..2 {
        let facts = table
            .seats()
            .get(index)
            .and_then(Option::as_ref)
            .ok_or("seat")?
            .participant();
        table.set_seat(
            seat(index),
            Some(SeatedPlayer::new(
                facts,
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

    let missing = table.apply_action(principal(0), ActionRequest::new(Action::Call));

    assert_eq!(missing, Err(BettingError::MissingSolver));
    assert_eq!(observe(&table)?, before);
    for selection in [&[0, 0][..], &[0, 0, 0], &[0, 0, 251]] {
        assert!(matches!(
            table.apply_action(
                principal(0),
                ActionRequest::new(Action::Call)
                    .with_solver(&solver)
                    .with_selection(selection)
            ),
            Err(BettingError::Chips(_))
        ));
        assert_eq!(observe(&table)?, before);
    }
    let foreign = ChangeTable::custom(&Denominations::new(&[1, 5])?, cap)?;
    assert!(matches!(
        table.apply_action(
            principal(0),
            ActionRequest::new(Action::Call).with_solver(&foreign)
        ),
        Err(BettingError::Chips(_))
    ));
    assert_eq!(observe(&table)?, before);
    let small = ChangeTable::custom(&denominations, CirculatingCap::new(100)?)?;
    assert!(matches!(
        table.apply_action(
            principal(0),
            ActionRequest::new(Action::Call).with_solver(&small)
        ),
        Err(BettingError::Chips(_))
    ));
    assert_eq!(observe(&table)?, before);
    table.apply_action(
        principal(0),
        ActionRequest::new(Action::Call)
            .with_solver(&solver)
            .with_selection(&[0, 0, 13]),
    )?;
    let hand = table.hand().ok_or("hand")?;
    let player = hand.player(seat(0))?;
    assert_eq!(player.stack(), amount(900));
    assert_eq!(player.inventory().ok_or("inventory")?.value(), amount(900));
    assert_eq!(hand.total_value()?, amount(2000));
    let before = observe(&table)?;
    assert_eq!(
        table.apply_action(
            principal(1),
            ActionRequest::new(Action::Check).with_selection(&[])
        ),
        Err(BettingError::UnexpectedPayment)
    );
    assert_eq!(observe(&table)?, before);
    table.apply_action(
        principal(1),
        ActionRequest::new(Action::RaiseTo(amount(300))).with_solver(&solver),
    )?;
    let hand = table.hand().ok_or("hand")?;
    let player = hand.player(seat(1))?;
    assert_eq!(player.stack(), amount(700));
    assert_eq!(
        player.inventory().ok_or("inventory")?.value(),
        player.stack()
    );
    assert_eq!(hand.total_value()?, amount(2000));
    Ok(())
}
