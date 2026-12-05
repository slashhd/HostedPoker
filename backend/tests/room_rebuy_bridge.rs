//! Generic rebuy policy and retained solver ownership through the room bridge.

#[path = "support/actor_fake.rs"]
mod fake;
#[path = "room_rebuy/lifecycle.rs"]
mod lifecycle;
#[path = "room_rebuy/fixtures.rs"]
mod rebuy_fixture;

use backend::{
    engine::{chips::Inventory, errors::EngineError, money::ChipAmount},
    ws::game::RoomGame,
};
use fixture::{Result, hand, player};
use openholdem_backend as backend;
use rebuy_fixture as fixture;
use rebuy_fixture::{amount, games};

fn waiting_contract(mut game: impl RoomGame, custom: bool) -> Result {
    let bounds: &[u64] = if custom {
        &[999, 1000, 1001]
    } else {
        &[0, 99, 100, 10_000, 10_001]
    };
    for &value in bounds {
        let before = game.balance(player(5))?;
        let accepted = if custom {
            value == 1000
        } else {
            (100..=10_000).contains(&value)
        };
        let result = game.rebuy(player(5), amount(value)?);
        if accepted {
            assert_eq!(result, Ok(()));
            let balance = game.balance(player(5))?;
            assert_eq!(balance.stack, amount(value)?);
            assert_eq!(
                balance.inventory.as_ref().map(Inventory::value),
                before
                    .inventory
                    .as_ref()
                    .map(|_| amount(value))
                    .transpose()?
            );
            assert_eq!(
                game.rebuy(player(5), amount(value)?),
                Err(EngineError::IllegalAction)
            );
            assert_eq!(game.balance(player(5))?.stack, balance.stack);
            assert_eq!(game.balance(player(5))?.inventory, balance.inventory);
            game.release(player(5))?;
            game.admit(rebuy_fixture::grant(5, ChipAmount::ZERO, before.inventory))?;
        } else {
            assert_eq!(result, Err(EngineError::IllegalAction));
            assert_eq!(game.balance(player(5))?.stack, before.stack);
            assert_eq!(game.balance(player(5))?.inventory, before.inventory);
        }
    }
    assert_eq!(
        game.rebuy(player(0), amount(1000)?),
        Err(EngineError::IllegalAction)
    );
    assert_eq!(game.balance(player(0))?.stack, amount(1000)?);
    Ok(())
}

#[test]
fn generic_rebuy_enforces_automatic_bounds_custom_fixed_amount_and_single_grant() -> Result {
    for physical in [false, true] {
        for custom in [false, true] {
            let (real, fake, _) = games(physical, custom)?;
            waiting_contract(real, custom)?;
            waiting_contract(fake, custom)?;
        }
    }
    Ok(())
}

fn sit_out_contract(mut game: impl RoomGame, first_actor: u32) -> Result {
    game.set_sit_out(player(5), true)?;
    game.rebuy(player(5), amount(1000)?)?;
    assert!(game.is_sitting_out(player(5))?);
    assert_eq!(game.prepare_start(hand(1))?.participants().len(), 2);
    game.set_sit_out(player(5), false)?;
    let start = game.prepare_start(hand(1))?;
    let participant = start.participant(player(5))?;
    assert_eq!(participant.user_id(), Some(rebuy_fixture::user()));
    assert_eq!(participant.starting_stack(), amount(1000)?);
    assert_eq!(start.participants().len(), 3);
    game.start_hand(start)?;
    assert_eq!(game.current_actor(), Some(player(first_actor)));
    Ok(())
}

#[test]
fn generic_rebuy_preserves_registered_identity_and_sit_out_until_explicit_sit_in() -> Result {
    for physical in [false, true] {
        for custom in [false, true] {
            let (real, fake, _) = games(physical, custom)?;
            sit_out_contract(real, 2)?;
            sit_out_contract(fake, 0)?;
        }
    }
    Ok(())
}

#[test]
fn generic_rebuy_counts_sitting_out_circulation_and_accepts_exact_cap() -> Result {
    for physical in [false, true] {
        for custom in [false, true] {
            for accepted in [false, true] {
                let (real, fake, _) = games(physical, custom)?;
                let buy_in = if custom { 1000 } else { 100 };
                cap_contract(real, buy_in, accepted)?;
                cap_contract(fake, buy_in, accepted)?;
            }
        }
    }
    Ok(())
}

fn cap_contract(mut game: impl RoomGame, buy_in: u64, accepted: bool) -> Result {
    let earned = 999_000 - buy_in + u64::from(!accepted);
    let old = game.release(player(2))?;
    let inventory = old
        .inventory
        .map(|inventory| {
            let mut counts = vec![0; inventory.counts().len()];
            *counts.first_mut().ok_or("unit denomination")? = u32::try_from(earned)?;
            Ok::<_, Box<dyn std::error::Error>>(Inventory::new(
                inventory.denominations(),
                &counts,
                backend::engine::chips::CirculatingCap::new(1_000_000)?,
            )?)
        })
        .transpose()?;
    game.admit(rebuy_fixture::grant(2, amount(earned)?, inventory))?;
    game.set_sit_out(player(0), true)?;
    game.set_sit_out(player(2), true)?;
    let before = game.balance(player(5))?;
    let result = game.rebuy(player(5), amount(buy_in)?);
    assert_eq!(
        result,
        if accepted {
            Ok(())
        } else {
            Err(EngineError::IllegalAction)
        }
    );
    assert_eq!(
        game.balance(player(5))?.stack.value(),
        if accepted { buy_in } else { 0 }
    );
    if accepted {
        assert_eq!(
            game.balance(player(5))?
                .inventory
                .as_ref()
                .map(Inventory::value),
            before.inventory.map(|_| amount(buy_in)).transpose()?
        );
    } else {
        assert_eq!(game.balance(player(5))?.inventory, before.inventory);
    }
    assert!(game.is_sitting_out(player(0))?);
    assert!(game.is_sitting_out(player(2))?);
    Ok(())
}
