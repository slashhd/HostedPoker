//! Prepared custom solver identity and cap checks at actor construction.

use openholdem_backend::{
    engine::{
        chips::{CirculatingCap, Denominations, SolverCache},
        ids::PlayerId,
        money::ChipAmount,
        participants::Participant,
    },
    ws::{
        game::{RoomGame, SeatGrant},
        nlhe::NlheGame,
        settings::{RoomSettings, RoomSettingsInput},
    },
};

#[test]
fn constructor_rejects_missing_mismatched_or_underbounded_custom_lease()
-> Result<(), Box<dyn std::error::Error>> {
    let mut input = RoomSettingsInput::defaults("Custom")?;
    input.custom = Some(vec![(1, 0), (3, 0), (4, 500)]);
    let settings = RoomSettings::parse(input)?;
    let mut small = SolverCache::new(CirculatingCap::new(100)?);
    let mut full = SolverCache::new(CirculatingCap::new(1_000_000)?);
    let short = small.lease(&Denominations::new(&[1, 3, 4])?)?;
    let wrong = full.lease(&Denominations::new(&[1, 2])?)?;

    let results = [
        NlheGame::new(&settings, &[], None),
        NlheGame::new(&settings, &[], Some(short)),
        NlheGame::new(&settings, &[], Some(wrong)),
    ];

    assert!(results.iter().all(Result::is_err));
    let right = full.lease(&Denominations::new(&[1, 3, 4])?)?;
    assert!(NlheGame::new(&settings, &[], Some(right.clone())).is_ok());
    let automatic = RoomSettings::parse(RoomSettingsInput::defaults("Automatic")?)?;
    assert!(NlheGame::new(&automatic, &[], Some(right)).is_err());
    assert!(NlheGame::new(&automatic, &[], None).is_ok());
    Ok(())
}

#[test]
fn numeric_custom_constructor_keeps_lease_without_requiring_inventory()
-> Result<(), Box<dyn std::error::Error>> {
    let mut input = RoomSettingsInput::defaults("Numeric custom")?;
    input.custom = Some(vec![(1, 0), (3, 0), (4, 500)]);
    input.visuals = false;
    let settings = RoomSettings::parse(input)?;
    let mut pool = SolverCache::new(CirculatingCap::new(1_000_000)?);
    let lease = pool.lease(&Denominations::new(&[1, 3, 4])?)?;
    let player: PlayerId = "00000000-0000-0000-0000-000000000001".parse()?;
    let grant = SeatGrant {
        index: 0,
        participant: Participant::new(player, None, ChipAmount::new(2000)?),
        inventory: None,
    };

    let game = NlheGame::new(&settings, &[grant], Some(lease))?;

    let balance = game.balance(player)?;
    assert_eq!(balance.stack.value(), 2000);
    assert!(balance.inventory.is_none());
    Ok(())
}

#[test]
fn constructor_drops_provisional_lease_when_grant_is_rejected()
-> Result<(), Box<dyn std::error::Error>> {
    let mut input = RoomSettingsInput::defaults("Rejected custom")?;
    input.custom = Some(vec![(1, 0), (3, 0), (4, 500)]);
    let settings = RoomSettings::parse(input)?;
    let mut pool = SolverCache::with_resident_limit(CirculatingCap::new(1_000_000)?, 1);
    let lease = pool.lease(&Denominations::new(&[1, 3, 4])?)?;
    let grant = SeatGrant {
        index: 10,
        participant: Participant::new(
            "00000000-0000-0000-0000-000000000001".parse()?,
            None,
            ChipAmount::new(2000)?,
        ),
        inventory: None,
    };

    let rejected = NlheGame::new(&settings, &[grant], Some(lease));

    assert!(rejected.is_err());
    let _replacement = pool.lease(&Denominations::new(&[1, 2])?)?;
    assert_eq!(pool.resident_count(), 1);
    assert_eq!(pool.build_count().value(), 2);
    Ok(())
}
