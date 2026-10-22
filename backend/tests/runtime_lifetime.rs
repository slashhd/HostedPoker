//! Runtime cancellation, capacity and owned-task teardown regressions.
#[path = "runtime/fixture.rs"]
mod fixture;

use fixture::{Fixture, Result, creation, join};
use openholdem_backend::{
    auth::SessionToken,
    ws::{
        nlhe::NlheAdapter,
        runtime::{RoomRuntime, RuntimeError},
        settings::{RoomSettings, RoomSettingsInput},
    },
};
use std::{future::Future, task::Poll, time::Duration};

#[tokio::test]
async fn cancelled_creation_and_invalid_source_leave_no_grants() -> Result {
    let mut fixture = Fixture::new().await?;
    let token = fixture.guest().await?;
    let session = fixture.auth.authenticate(token.clone()).await?;
    let mut cancelled = Box::pin(
        fixture
            .rooms
            .create(fixture.context(&token), creation("Cancelled")?),
    );
    std::future::poll_fn(|context| {
        assert!(matches!(cancelled.as_mut().poll(context), Poll::Pending));
        Poll::Ready(())
    })
    .await;
    drop(cancelled);
    let forged = SessionToken::parse(&"0".repeat(64))?;

    let rejected = fixture
        .rooms
        .create(fixture.context(&forged), creation("Invalid")?)
        .await;

    assert!(matches!(rejected, Err(RuntimeError::Admission(_))));
    assert_eq!(fixture.registry.room_count(&session)?, 0);
    let created = fixture
        .rooms
        .create(fixture.context(&token), creation("After cancellation")?)
        .await?;
    assert!(created.admission.granted);
    fixture.close().await
}

#[tokio::test]
async fn runtime_drop_stops_actors_retires_codes_and_releases_seats() -> Result {
    let mut fixture = Fixture::new().await?;
    let token = fixture.guest().await?;
    let session = fixture.auth.authenticate(token.clone()).await?;
    let mut input = RoomSettingsInput::defaults("Custom drop proof")?;
    input.custom = Some(vec![(1, 0), (3, 0), (4, 500)]);
    let mut request = creation("Custom drop proof")?;
    request.settings = RoomSettings::parse(input)?;
    let created = fixture
        .rooms
        .create(fixture.context(&token), request)
        .await?;
    let identity = created.admission.handle.identity();
    let (replacement, owner) = RoomRuntime::start(fixture.registry.clone());
    let previous = std::mem::replace(&mut fixture.owner, owner);

    drop(previous);

    assert!(
        tokio::time::timeout(
            Duration::from_secs(5),
            created
                .actor
                .snapshot::<NlheAdapter>(&created.admission.handle)
        )
        .await?
        .is_err()
    );
    assert_eq!(fixture.registry.room_count(&session)?, 0);
    assert!(
        fixture
            .registry
            .join(fixture.context(&token), join(identity))
            .await
            .is_err()
    );
    assert!(matches!(
        fixture
            .rooms
            .create(fixture.context(&token), creation("Stopped")?)
            .await,
        Err(RuntimeError::Stopped)
    ));
    fixture.rooms = replacement;
    let next = fixture
        .rooms
        .create(fixture.context(&token), creation("Seat released")?)
        .await?;
    assert!(next.admission.granted);
    fixture.close().await
}

#[tokio::test]
async fn full_runtime_refuses_room_129_without_affecting_live_actors() -> Result {
    let mut fixture = Fixture::new().await?;
    let mut last = None;
    for _ in 0..128 {
        let token = fixture.guest().await?;
        last = Some(
            fixture
                .rooms
                .create(fixture.context(&token), creation("Bounded")?)
                .await?,
        );
    }
    let token = fixture.guest().await?;

    let overflow = fixture
        .rooms
        .create(fixture.context(&token), creation("Overflow")?)
        .await;

    assert!(matches!(overflow, Err(RuntimeError::Full)));
    let last = last.ok_or("missing live room")?;
    assert_eq!(
        last.actor
            .snapshot::<NlheAdapter>(&last.admission.handle)
            .await?
            .view
            .seats
            .len(),
        1
    );
    let session = fixture.auth.authenticate(token).await?;
    assert_eq!(fixture.registry.room_count(&session)?, 128);
    println!("128 real actors live; room 129 refused before publication");
    fixture.close().await
}
