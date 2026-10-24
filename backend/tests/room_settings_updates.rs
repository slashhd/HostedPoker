//! Guarded generic settings replacement through public actor handles.

#[path = "support/database.rs"]
mod database;
#[path = "support/settings_edges.rs"]
mod edges;
#[path = "support/actor_fake.rs"]
mod fake;
#[path = "support/settings_generic.rs"]
mod generic;
#[path = "support/settings_mailbox.rs"]
mod mailbox;
#[path = "support/rooms.rs"]
#[expect(
    dead_code,
    reason = "shared admission fixture includes account helpers"
)]
mod rooms;
use openholdem_backend as backend;

use openholdem_backend::{
    engine::money::ChipAmount,
    ws::{
        PreparedSettings,
        actor::RoomActor,
        clock::TokioClock,
        nlhe::{NlheAdapter, NlheGame},
        settings::{RoomSettings, RoomSettingsInput},
    },
};
use std::sync::Arc;

#[tokio::test]
async fn replacement_reassigns_the_sole_admin_grant_when_preflight_succeeds() -> rooms::TestResult {
    let mut fixture = rooms::Fixture::new().await?;
    let token = fixture.guest().await?;
    let owner = fixture
        .registry
        .create(fixture.context(&token), rooms::creation("Before", 6)?)
        .await?
        .handle;
    let before = owner.seat()?;
    let identity = owner.identity();
    let (actor, handle, mut settlements) = RoomActor::attach(
        &owner,
        |settings, grants| NlheGame::new(settings, grants, None),
        Arc::new(TokioClock),
    )?;
    let task = tokio::spawn(actor.run());
    let mut input = RoomSettingsInput::defaults("After")?;
    input.bounds.starting = ChipAmount::new(4000)?;
    input.bounds.small_blind = ChipAmount::new(25)?;
    input.bounds.big_blind = ChipAmount::new(50)?;
    input.timer_seconds = 15;
    input.seats = 2;
    handle.check_settings(&owner).await?;

    let revision = handle
        .replace_settings(
            &owner,
            PreparedSettings::new(RoomSettings::parse(input)?, |settings, grants| {
                NlheGame::new(settings, grants, None)
            }),
        )
        .await?;

    assert_eq!(revision.value(), 1);
    assert_eq!(owner.identity(), identity);
    let after = owner.seat()?;
    assert_eq!(
        (after.index, after.player_id, after.admin),
        (before.index, before.player_id, before.admin)
    );
    assert_eq!(after.stack.value(), 4000);
    assert_eq!(after.inventory.ok_or("inventory")?.value().value(), 4000);
    assert_eq!(owner.occupancy()?.1.value(), 4000);
    assert_eq!(owner.settings()?.name(), "After");
    assert_eq!(
        handle.snapshot::<NlheAdapter>(&owner).await?.revision,
        revision
    );
    let observer = fixture.service.authenticate(token).await?;
    let lobby = fixture.registry.lobby_snapshot(&observer).await?;
    let summary = lobby.rooms.first().ok_or("room summary")?;
    assert_eq!(summary.settings.name, "After");
    assert_eq!(
        summary.settings.timer,
        backend::protocol::dto::settings::TurnTimer::Seconds15 {}
    );
    let guest = fixture.guest().await?;
    let mut invalid = rooms::join(identity);
    invalid.buy_in = Some(ChipAmount::new(500)?);
    assert!(
        fixture
            .registry
            .join(fixture.context(&guest), invalid)
            .await
            .is_err()
    );
    let joined = fixture
        .registry
        .join(fixture.context(&guest), rooms::join(identity))
        .await?;
    assert_eq!(joined.handle.seat()?.stack.value(), 4000);
    tokio::time::pause();
    let now = tokio::time::Instant::now();
    handle.start(&owner).await?;
    let started = handle.snapshot::<NlheAdapter>(&owner).await?;
    assert_eq!(
        started.turn.ok_or("turn")?.deadline,
        now + std::time::Duration::from_secs(15)
    );
    let mut stacks: Vec<_> = started
        .view
        .seats
        .iter()
        .map(|seat| seat.stack.value())
        .collect();
    stacks.sort_unstable();
    assert_eq!(stacks, [3950, 3975]);
    tokio::time::advance(std::time::Duration::from_secs(15)).await;
    let request = settlements.recv().await.ok_or("settlement request")?;
    let settling = handle.snapshot::<NlheAdapter>(&owner).await?.settling;
    tokio::time::resume();
    drop(request);
    task.abort();
    let cancelled = task.await.is_err_and(|error| error.is_cancelled());
    fixture.close().await?;
    drop(fixture);
    assert!(settling);
    assert!(cancelled);
    Ok(())
}
