//! Runtime creation-limit integration regression.
#[path = "runtime/fixture.rs"]
mod fixture;

use fixture::{Fixture, Result, creation, join};
use openholdem_backend::{
    chip_service::with_custom_solver,
    engine::{chips::Denominations, ids::RoomId},
    ws::{
        admission::{AdmissionError, CreateRoom},
        runtime::{RoomRuntime, RuntimeError},
        settings::{RoomSettings, RoomSettingsInput},
    },
};
use std::time::Duration;

#[tokio::test]
async fn exhausted_creation_budget_rejects_custom_room_before_busy_solver() -> Result {
    let mut fixture = Fixture::new().await?;
    let token = fixture.guest().await?;
    let session = fixture.auth.authenticate(token.clone()).await?;
    for _ in 0..3 {
        let created = fixture
            .rooms
            .create(fixture.context(&token), creation("Budget charge")?)
            .await?;
        fixture
            .rooms
            .join(
                fixture.context(&token),
                join(created.admission.handle.identity()),
            )
            .await?;
        fixture.owner.shutdown().await?;
        (fixture.rooms, fixture.owner) = RoomRuntime::start(fixture.registry.clone());
    }
    let mut input = RoomSettingsInput::defaults("Limited custom")?;
    input.custom = Some(vec![(1, 0), (3, 0), (4, 500)]);
    let request = CreateRoom {
        hidden: false,
        settings: RoomSettings::parse(input)?,
        password: None,
    };
    let key = Denominations::new(&[1, 3, 4])?;
    let (entered_tx, entered_rx) = tokio::sync::oneshot::channel();
    let (release_tx, release_rx) = std::sync::mpsc::sync_channel(1);
    let worker = tokio::spawn(with_custom_solver(key, move |_| {
        let entered = entered_tx.send(()).is_ok();
        let released = release_rx.recv_timeout(Duration::from_secs(10)).is_ok();
        Ok((entered, released))
    }));
    entered_rx.await?;

    let result = fixture.rooms.create(fixture.context(&token), request).await;

    let room_count = fixture.registry.room_count(&session);
    let seat = fixture
        .auth
        .reserve_seat(token, RoomId::from_uuid(uuid::Uuid::nil()))
        .await;
    let seat_available = seat.is_ok();
    drop(seat);
    release_tx.send(())?;
    let worker_result = worker.await?;
    let cleanup = fixture.close().await;
    drop(fixture);
    println!("quota-exhausted custom creation: {result:?}");
    assert_eq!(worker_result?, (true, true));
    cleanup?;
    assert_eq!(room_count?, 0);
    assert!(seat_available, "rejected creation retained a seat");
    assert!(matches!(
        result,
        Err(RuntimeError::Admission(AdmissionError::Limited))
    ));
    Ok(())
}
