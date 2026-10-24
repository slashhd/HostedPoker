//! Native production settings preparation regression tests.
#[path = "runtime/settings_authority.rs"]
mod authority;
#[path = "runtime/fixture.rs"]
mod fixture;
#[path = "runtime/settings_lease.rs"]
mod lease;
#[path = "runtime/settings_modes.rs"]
mod modes;
#[path = "runtime/settings_worker.rs"]
mod worker;

use fixture::{Fixture, Result, creation};
use openholdem_backend::{
    engine::money::ChipAmount,
    ws::{
        nlhe::NlheAdapter,
        runtime::RoomRuntime,
        settings::{RoomSettings, RoomSettingsInput},
    },
};

static CUSTOM: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn custom(coin: u64, visuals: bool) -> Result<RoomSettings> {
    let mut input = RoomSettingsInput::defaults("Custom replacement")?;
    input.bounds.starting = ChipAmount::new(2400)?;
    input.custom = Some(vec![(1, 0), (3, 0), (coin, u32::try_from(2400 / coin)?)]);
    input.visuals = visuals;
    input.seats = 2;
    Ok(RoomSettings::parse(input)?)
}

#[tokio::test]
async fn automatic_update_reassigns_grant_without_charging_creation_quota() -> Result {
    let mut fixture = Fixture::new().await?;
    let token = fixture.guest().await?;
    let created = fixture
        .rooms
        .create(fixture.context(&token), creation("Before")?)
        .await?;
    let member = &created.admission.handle;
    let before = member.seat()?;
    let code = member.code()?.to_owned();
    let identity = member.identity();
    for revision in 1..=5 {
        let mut input = RoomSettingsInput::defaults("After")?;
        input.bounds.starting = ChipAmount::new(4000)?;
        let settings = RoomSettings::parse(input)?;

        let updated = fixture
            .rooms
            .update_settings(&created.actor, member, settings)
            .await?;

        assert_eq!(updated.value(), revision);
        let snapshot = created.actor.snapshot::<NlheAdapter>(member).await?;
        assert_eq!(snapshot.revision, updated);
        assert_eq!(member.occupancy()?, (1, ChipAmount::new(4000)?));
    }
    let after = member.seat()?;
    assert_eq!(
        (after.index, after.player_id, after.admin),
        (before.index, before.player_id, before.admin)
    );
    assert_eq!(member.identity(), identity);
    assert_eq!(member.code()?, code);
    assert_eq!(after.inventory.ok_or("inventory")?.value().value(), 4000);
    fixture.owner.shutdown().await?;
    for name in ["Second creation", "Third creation"] {
        let (rooms, mut owner) = RoomRuntime::start(fixture.registry.clone());
        let room = rooms
            .create(fixture.context(&token), creation(name)?)
            .await?;
        assert!(room.admission.granted);
        assert!(owner.shutdown().await?.is_empty());
        drop(room);
    }
    fixture.close().await
}
