use super::{
    CUSTOM, custom,
    fixture::{Fixture, Result, creation, join},
};
use openholdem_backend::{
    auth::Password,
    engine::money::ChipAmount,
    ws::{
        RoomHandle,
        admission::AdmissionError,
        nlhe::NlheAdapter,
        runtime::RuntimeError,
        settings::{RoomSettings, RoomSettingsInput},
    },
};

#[tokio::test]
async fn mode_transitions_replace_exact_grants_and_later_admission_policy() -> Result {
    let _serial = CUSTOM.lock().await;
    let mut fixture = Fixture::new().await?;
    let token = fixture.guest().await?;
    let mut request = creation("Locked before")?;
    request.password = Some(Password::room("room password")?);
    let created = fixture
        .rooms
        .create(fixture.context(&token), request)
        .await?;
    let member = &created.admission.handle;
    let identity = member.identity();
    let code = member.code()?.to_owned();
    let before = member.seat()?;
    for (index, (coin, visuals)) in [(4, true), (6, true), (8, false)].into_iter().enumerate() {
        let settings = custom(coin, visuals)?;

        let revision = fixture
            .rooms
            .update_settings(&created.actor, member, settings)
            .await?;

        assert_eq!(revision.value(), u64::try_from(index)? + 1);
        let settings = member.settings()?;
        let bounds = settings.bounds();
        assert_eq!(
            (
                bounds.minimum.value(),
                bounds.starting.value(),
                bounds.maximum.value()
            ),
            (2400, 2400, 2400)
        );
        let seat = member.seat()?;
        assert_eq!(seat.stack.value(), 2400);
        assert_eq!(seat.inventory.is_some(), visuals);
        if let Some(inventory) = seat.inventory {
            assert_eq!(inventory.counts(), [0, 0, u32::try_from(2400 / coin)?]);
            assert_eq!(inventory.value().value(), 2400);
        }
        let projected = created.actor.snapshot::<NlheAdapter>(member).await?;
        assert_eq!(projected.revision, revision);
        let projected_seat = projected.view.seats.first().ok_or("seat")?;
        assert_eq!(projected_seat.inventory.is_some(), visuals);
        assert_eq!(member.occupancy()?, (1, ChipAmount::new(2400)?));
    }
    let mut input = RoomSettingsInput::defaults("Automatic after")?;
    input.seats = 2;
    input.bounds.minimum = ChipAmount::new(3000)?;
    input.bounds.starting = ChipAmount::new(4000)?;
    input.bounds.maximum = ChipAmount::new(5000)?;
    let settings = RoomSettings::parse(input)?;
    let revision = fixture
        .rooms
        .update_settings(&created.actor, member, settings)
        .await?;
    assert_eq!(revision.value(), 4);
    let after = member.seat()?;
    assert_eq!(
        (after.index, after.player_id, after.admin),
        (before.index, before.player_id, before.admin)
    );
    assert_eq!(member.identity(), identity);
    assert_eq!(member.code()?, code);
    assert_eq!(after.inventory.ok_or("inventory")?.value().value(), 4000);
    admission(&mut fixture, member).await?;
    fixture.close().await
}

async fn admission(fixture: &mut Fixture, member: &RoomHandle) -> Result {
    let identity = member.identity();
    let guest = fixture.guest().await?;
    assert!(matches!(
        fixture
            .rooms
            .join(fixture.context(&guest), join(identity))
            .await,
        Err(RuntimeError::Admission(AdmissionError::Password))
    ));
    let mut invalid = join(identity);
    invalid.password = Some(Password::room("room password")?);
    invalid.buy_in = Some(ChipAmount::new(2000)?);
    assert!(matches!(
        fixture.rooms.join(fixture.context(&guest), invalid).await,
        Err(RuntimeError::Admission(AdmissionError::Chips(_)))
    ));
    for granted in [true, false] {
        let mut request = join(identity);
        request.password = Some(Password::room("room password")?);
        let admitted = fixture.rooms.join(fixture.context(&guest), request).await?;
        assert_eq!(admitted.granted, granted);
        assert_eq!(admitted.handle.seat()?.stack.value(), 4000);
        assert_eq!(member.occupancy()?, (2, ChipAmount::new(8000)?));
    }
    let third = fixture.guest().await?;
    let mut request = join(identity);
    request.password = Some(Password::room("room password")?);
    assert!(matches!(
        fixture.rooms.join(fixture.context(&third), request).await,
        Err(RuntimeError::Admission(AdmissionError::Full))
    ));
    Ok(())
}
