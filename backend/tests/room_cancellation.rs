//! Public-service cancellation probes stop preparation before room publication.
use openholdem_backend::{
    auth::{Password, SessionToken},
    ws::{
        admission::{AdmissionError, CreateRoom},
        settings::{RoomSettings, RoomSettingsInput},
    },
};
use std::{
    future::Future,
    task::{Context, Waker},
};
#[path = "support/database.rs"]
mod database;
#[path = "support/rooms.rs"]
mod support;
use support::{Fixture, TestResult};

#[tokio::test]
async fn repeated_cancelled_hash_and_solver_preparation_never_publish_membership() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let account = fixture.register("Cancellation").await?;
    for _ in 0..5 {
        let requester = fixture.guest().await?;
        let request = CreateRoom {
            hidden: false,
            settings: RoomSettings::parse(RoomSettingsInput::defaults("Cancelled password")?)?,
            password: Some(Password::room("room password")?),
        };
        let mut operation = Box::pin(
            fixture
                .registry
                .create(fixture.context(&requester), request),
        );
        assert!(
            operation
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
        );
        let authority = fixture.service.authenticate(requester.clone()).await?;
        assert!(
            operation
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
        );
        drop(operation);
        assert_eq!(fixture.registry.room_count(&authority)?, 0);
        fixture.service.mutate(support::logout(&requester)?).await?;
    }
    let mut input = RoomSettingsInput::defaults("Cancelled custom")?;
    input.custom = Some(vec![(1, 0), (3, 0), (4, 500)]);
    let mut operation = Box::pin(fixture.registry.create(
        fixture.context(&account),
        CreateRoom {
            hidden: false,
            settings: RoomSettings::parse(input)?,
            password: None,
        },
    ));
    assert!(
        operation
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
            .is_pending()
    );
    let authority = fixture.service.authenticate(account.clone()).await?;
    let polled = operation
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()));
    assert!(polled.is_pending());
    drop(operation);
    assert_eq!(fixture.registry.room_count(&authority)?, 0);
    fixture.service.mutate(support::logout(&account)?).await?;
    let guest = fixture.guest().await?;
    let room = fixture
        .registry
        .create(
            fixture.context(&guest),
            support::creation("After interruptions", 2)?,
        )
        .await?;
    let joined = fixture
        .registry
        .join(
            fixture.context(&guest),
            support::join(room.handle.identity()),
        )
        .await?;
    assert!(!joined.granted);
    assert_eq!(joined.handle.occupancy()?.0, 1);
    let forged = SessionToken::parse(&"0".repeat(64))?;
    assert!(matches!(
        fixture
            .registry
            .join(
                fixture.context(&forged),
                support::join(room.handle.identity())
            )
            .await,
        Err(AdmissionError::Auth(_))
    ));
    fixture.close().await
}
