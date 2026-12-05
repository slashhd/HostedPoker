//! Authenticated native between-hand self-departure and persistent succession.

#[path = "support/database.rs"]
mod database;
#[path = "support/departure_edges.rs"]
mod edges;
#[path = "support/rooms.rs"]
mod rooms;
#[path = "support/departure_fixture.rs"]
mod support;
#[path = "support/departure_wire.rs"]
mod wire;

use openholdem_backend::ws::{
    actor::RoomActor, clock::TokioClock, commands::ActorError, nlhe::NlheGame,
};
use std::sync::Arc;

#[tokio::test]
async fn native_departure_updates_real_authenticated_remaining_websockets() -> rooms::TestResult {
    let mut fixture = rooms::Fixture::new().await?;
    let mut table = support::Table::new(&mut fixture, 2, 4).await?;
    let result = wire::exercise(&fixture, &mut table)
        .await
        .map_err(|error| error.to_string());
    let actor_cleanup = table.close().await.map_err(|error| error.to_string());
    let fixture_cleanup = fixture.close().await.map_err(|error| error.to_string());
    drop(fixture);
    actor_cleanup?;
    fixture_cleanup?;
    result?;
    Ok(())
}

#[tokio::test]
async fn oldest_held_succession_uses_pre_and_post_attach_admission_not_uuid() -> rooms::TestResult {
    let mut fixture = rooms::Fixture::new().await?;
    let table = support::Table::new(&mut fixture, 2, 4).await?;
    let players = (0..4)
        .map(|index| table.player(index))
        .collect::<Result<Vec<_>, _>>()?;
    assert!(
        players
            .windows(2)
            .all(|pair| matches!(pair, [older, younger] if older > younger))
    );
    let rejoin = fixture
        .registry
        .join(
            fixture.context(table.token(1)?),
            rooms::join(table.member(0)?.identity()),
        )
        .await?;
    assert!(!rejoin.granted);

    let first = table.handle.depart_between_hands(table.member(0)?).await?;

    assert_eq!(first.admin, *players.get(1).ok_or("second")?);
    assert!(table.member(1)?.seat()?.admin);
    assert!(!table.member(2)?.seat()?.admin);
    let second = table.handle.depart_between_hands(table.member(1)?).await?;
    assert_eq!(second.admin, *players.get(2).ok_or("third")?);
    assert_eq!(second.revision, first.revision.checked_next()?);
    table.close().await?;
    fixture.close().await
}

#[tokio::test]
async fn nonadmin_self_departure_preserves_the_incumbent() -> rooms::TestResult {
    let mut fixture = rooms::Fixture::new().await?;
    let table = support::Table::new(&mut fixture, 1, 3).await?;
    let admin = table.player(0)?;
    let before = table
        .handle
        .snapshot::<openholdem_backend::ws::nlhe::NlheAdapter>(table.member(0)?)
        .await?;

    let receipt = table.handle.depart_between_hands(table.member(1)?).await?;

    assert_eq!(receipt.admin, admin);
    assert_eq!(receipt.revision, before.revision.checked_next()?);
    assert!(table.member(0)?.seat()?.admin);
    assert!(!table.member(2)?.seat()?.admin);
    table.close().await?;
    fixture.close().await
}

#[tokio::test]
async fn departure_transfers_authority_and_releases_the_global_fence() -> rooms::TestResult {
    let mut fixture = rooms::Fixture::new().await?;
    let token = fixture.register("DepartureOwner").await?;
    let guest = fixture.guest().await?;
    let mut input = openholdem_backend::ws::settings::RoomSettingsInput::defaults("Departure")?;
    input.visuals = false;
    let request = openholdem_backend::ws::admission::CreateRoom {
        hidden: false,
        settings: openholdem_backend::ws::settings::RoomSettings::parse(input)?,
        password: None,
    };
    let owner = fixture
        .registry
        .create(fixture.context(&token), request)
        .await?
        .handle;
    let member = fixture
        .registry
        .join(fixture.context(&guest), rooms::join(owner.identity()))
        .await?
        .handle;
    let (actor, handle, _) = RoomActor::attach(
        &owner,
        |settings, grants| NlheGame::new(settings, grants, None),
        Arc::new(TokioClock),
    )?;
    let task = tokio::spawn(actor.run());
    let before = owner.seat()?;

    let receipt = handle.depart_between_hands(&owner).await?;

    assert_eq!(receipt.revision.value(), 1);
    assert_eq!(receipt.admin, member.seat()?.player_id);
    assert_eq!(receipt.released_balance.stack, before.stack);
    assert_eq!(receipt.released_balance.inventory, before.inventory);
    assert!(receipt.released_balance.inventory.is_none());
    assert!(member.seat()?.admin);
    assert!(owner.seat().is_err());
    assert_eq!(member.occupancy()?.0, 1);
    assert_eq!(member.occupancy()?.1.value(), 2000);
    assert!(matches!(
        handle.pause(&owner).await,
        Err(ActorError::Forbidden)
    ));
    handle.pause(&member).await?;
    handle.resume(&member).await?;
    let other = fixture
        .registry
        .create(fixture.context(&token), rooms::creation("Reused", 2)?)
        .await?;
    assert!(other.granted);
    assert!(matches!(
        fixture.service.mutate(rooms::logout(&token)?).await,
        Err(openholdem_backend::auth::AuthError::Seated)
    ));
    task.abort();
    assert!(task.await.is_err_and(|error| error.is_cancelled()));
    fixture.close().await
}
