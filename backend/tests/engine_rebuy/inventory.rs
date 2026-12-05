use crate::fixtures::*;
use openholdem_backend::engine::{
    chips::{BuyInBounds, ChipConfig, ChipError, CirculatingCap, Denominations, Inventory},
    ids::{PlayerId, UserId},
    nlhe::{
        seating::SeatedPlayer,
        state::{NlheState, RebuyError, StartError},
    },
    participants::Participant,
    types::SeatCount,
};
use uuid::Uuid;

#[test]
fn physical_automatic_rebuy_returns_exact_counts_and_new_matching_solver() -> TestResult {
    let cap = CirculatingCap::new(1_000_000)?;
    let mut table = table(6)?;
    let old = Denominations::automatic(100)?;
    table.set_seat(
        seat(0)?,
        Some(SeatedPlayer::new(
            player(0, 0)?.participant(),
            Some(Inventory::new(&old, &[0, 0, 0], cap)?),
            Availability::Ready,
        )?),
    )?;
    table.set_seat(seat(2)?, Some(player(2, 100)?))?;

    let solver = table
        .rebuy(seat(0)?, amount(1000)?)?
        .ok_or("automatic solver")?;

    let inventory = table
        .seats()
        .first()
        .and_then(Option::as_ref)
        .and_then(SeatedPlayer::inventory)
        .ok_or("inventory")?;
    assert_eq!(inventory.value(), amount(1000)?);
    assert_eq!(inventory.denominations().values(), &[1, 5, 25, 100]);
    assert_eq!(inventory.counts(), &[20, 11, 1, 9]);
    assert_ne!(inventory.denominations(), &old);
    assert_eq!(solver.denominations(), inventory.denominations());
    assert_eq!(solver.cap(), cap);
    assert_eq!(solver.storage_bytes(), 0);
    table.start_hand_with_entropy(HandPreparation::new(hand(1), &[&solver]), &mut entropy())?;
    assert_eq!(
        table.hand().ok_or("hand")?.player(seat(0)?)?.stack(),
        amount(990)?
    );
    Ok(())
}

#[test]
fn custom_rebuy_requires_fixed_amount_and_restores_template_only_in_physical_mode() -> TestResult {
    for physical in [false, true] {
        for value in [99, 100, 101] {
            let cap = CirculatingCap::new(1000)?;
            let config = ChipConfig::custom(
                BuyInBounds {
                    small_blind: amount(10)?,
                    big_blind: amount(20)?,
                    minimum: amount(20)?,
                    starting: amount(100)?,
                    maximum: amount(1000)?,
                },
                &[(4, 20), (1, 2), (3, 6)],
                cap,
            )?;
            let mut table = NlheState::new(SeatCount::new(6)?, config, None);
            let principal = PlayerId::from_uuid(Uuid::from_u128(42));
            let user = physical.then_some(UserId::from_uuid(Uuid::from_u128(43)));
            let inventory = physical
                .then(|| Inventory::new(&Denominations::new(&[1, 3, 4])?, &[0, 0, 0], cap))
                .transpose()?;
            table.set_seat(
                seat(5)?,
                Some(SeatedPlayer::new(
                    Participant::new(principal, user, amount(0)?),
                    inventory,
                    Availability::SittingOut,
                )?),
            )?;
            let before = table.seats().to_vec();

            let result = table.rebuy(seat(5)?, amount(value)?);

            if value == 100 {
                assert!(result?.is_none());
                let current = table
                    .seats()
                    .get(5)
                    .and_then(Option::as_ref)
                    .ok_or("seat")?;
                assert_eq!(
                    current.participant(),
                    Participant::new(principal, user, amount(100)?)
                );
                assert_eq!(current.availability(), Availability::SittingOut);
                assert_eq!(
                    current.inventory().map(Inventory::counts),
                    physical.then_some([2, 6, 20].as_slice())
                );
                assert_eq!(
                    current
                        .inventory()
                        .map(|inventory| inventory.denominations().values()),
                    physical.then_some([1, 3, 4].as_slice())
                );
            } else {
                assert_eq!(
                    result.err(),
                    Some(RebuyError::State(StartError::Chips(ChipError::BuyIn)))
                );
                assert_eq!(table.seats(), before);
            }
        }
    }
    Ok(())
}

#[test]
fn physical_cap_failure_retains_empty_inventory_and_does_not_return_a_solver() -> TestResult {
    let cap = CirculatingCap::new(1000)?;
    let config = ChipConfig::automatic(
        BuyInBounds {
            small_blind: amount(10)?,
            big_blind: amount(20)?,
            minimum: amount(100)?,
            starting: amount(100)?,
            maximum: amount(1000)?,
        },
        cap,
    )?;
    let mut table = NlheState::new(SeatCount::new(6)?, config, None);
    table.set_seat(
        seat(0)?,
        Some(SeatedPlayer::new(
            player(0, 0)?.participant(),
            Some(Inventory::new(
                &Denominations::automatic(100)?,
                &[0, 0, 0],
                cap,
            )?),
            Availability::Waiting,
        )?),
    )?;
    table.set_seat(seat(5)?, Some(player(5, 901)?))?;
    let before = table.seats().to_vec();

    assert_eq!(
        table.rebuy(seat(0)?, amount(100)?).err(),
        Some(RebuyError::State(StartError::Chips(
            ChipError::CirculatingLimit
        )))
    );

    assert_eq!(table.seats(), before);
    Ok(())
}
