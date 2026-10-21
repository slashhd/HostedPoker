use super::{
    probe, rooms,
    support::{self, Harness},
};
use futures_util::{SinkExt, StreamExt};
use std::{sync::atomic::Ordering, time::Duration};
use tokio_tungstenite::tungstenite::Message;

#[tokio::test]
async fn matching_heartbeat_pong_renews_without_protected_command() -> rooms::TestResult {
    let mut harness = Harness::new().await?;
    let lease = harness
        .fixture
        .service
        .authenticate(harness.tokens[0].clone())
        .await?;
    let mut socket = harness.connect(0).await?;
    support::hello(&mut socket, &harness.tokens[0]).await?;
    probe::settle(&harness, &mut socket).await?;
    harness.clock.0.store(1_043_199, Ordering::SeqCst);

    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(15)).await;
    tokio::time::resume();
    let ping = tokio::time::timeout(Duration::from_secs(5), socket.next())
        .await?
        .ok_or("closed")??;
    let Message::Ping(bytes) = ping else {
        return Err("expected actual heartbeat Ping".into());
    };
    assert_eq!(bytes.as_ref(), b"openholdem");
    socket.send(Message::Pong(bytes)).await?;
    probe::invalid_roundtrip(&mut socket).await?;
    probe::invalid_roundtrip(&mut socket).await?;
    probe::fence(&harness).await?;
    harness.clock.0.store(1_043_201, Ordering::SeqCst);

    assert!(lease.is_valid());
    assert_eq!(
        probe::metadata(&harness).await?,
        (1_043_199, 1_086_399, 1_604_800)
    );
    probe::settle(&harness, &mut socket).await?;
    probe::disconnect(&mut socket).await?;
    harness.close().await
}

#[tokio::test]
async fn inactivity_expires_original_registered_lease() -> rooms::TestResult {
    let mut harness = Harness::new().await?;
    let lease = harness
        .fixture
        .service
        .authenticate(harness.tokens[0].clone())
        .await?;
    let mut socket = harness.connect(0).await?;
    support::hello(&mut socket, &harness.tokens[0]).await?;
    probe::settle(&harness, &mut socket).await?;

    harness.clock.0.store(1_043_200, Ordering::SeqCst);

    assert!(!lease.is_valid());
    assert_eq!(
        probe::metadata(&harness).await?,
        (1_000_000, 1_043_200, 1_604_800)
    );
    socket
        .send(Message::Pong(b"openholdem".as_slice().into()))
        .await?;
    support::closed(&mut socket).await?;
    assert!(matches!(
        harness
            .fixture
            .service
            .authenticate(harness.tokens[0].clone())
            .await,
        Err(openholdem_backend::auth::AuthError::Session)
    ));
    harness.close().await
}

#[tokio::test]
async fn malformed_commands_and_wrong_pong_do_not_renew() -> rooms::TestResult {
    let mut harness = Harness::new().await?;
    let lease = harness
        .fixture
        .service
        .authenticate(harness.tokens[0].clone())
        .await?;
    let mut socket = harness.connect(0).await?;
    support::hello(&mut socket, &harness.tokens[0]).await?;
    probe::settle(&harness, &mut socket).await?;

    harness.clock.0.store(1_043_199, Ordering::SeqCst);
    socket
        .send(Message::Pong(b"wrong".as_slice().into()))
        .await?;
    probe::invalid_roundtrip(&mut socket).await?;
    probe::invalid_roundtrip(&mut socket).await?;
    probe::fence(&harness).await?;
    harness.clock.0.store(1_043_201, Ordering::SeqCst);

    assert!(!lease.is_valid());
    assert_eq!(
        probe::metadata(&harness).await?,
        (1_000_000, 1_043_200, 1_604_800)
    );
    socket
        .send(Message::Pong(b"openholdem".as_slice().into()))
        .await?;
    support::closed(&mut socket).await?;
    harness.close().await
}

#[tokio::test]
async fn continuous_registered_activity_stops_at_original_seven_day_absolute() -> rooms::TestResult
{
    let mut harness = Harness::new().await?;
    let lease = harness
        .fixture
        .service
        .authenticate(harness.tokens[0].clone())
        .await?;
    let mut socket = harness.connect(0).await?;
    support::hello(&mut socket, &harness.tokens[0]).await?;
    probe::settle(&harness, &mut socket).await?;

    for step in 1..=14 {
        tokio::time::pause();
        tokio::time::advance(Duration::from_secs(2)).await;
        tokio::time::resume();
        harness
            .clock
            .0
            .store(1_000_000 + step * 43_199, Ordering::SeqCst);
        probe::settle(&harness, &mut socket).await?;
        assert!(lease.is_valid());
    }
    harness.clock.0.store(1_604_800, Ordering::SeqCst);

    assert!(!lease.is_valid());
    assert_eq!(
        probe::metadata(&harness).await?,
        (1_604_786, 1_604_800, 1_604_800)
    );
    socket
        .send(Message::Pong(b"openholdem".as_slice().into()))
        .await?;
    support::closed(&mut socket).await?;
    harness.close().await
}

#[tokio::test]
async fn guest_activity_never_extends_original_twenty_four_hour_expiry() -> rooms::TestResult {
    let mut harness = Harness::new().await?;
    let lease = harness
        .fixture
        .service
        .authenticate(harness.tokens[1].clone())
        .await?;
    let mut socket = harness.connect(1).await?;
    support::hello(&mut socket, &harness.tokens[1]).await?;
    harness.clock.0.store(1_086_399, Ordering::SeqCst);

    probe::settle(&harness, &mut socket).await?;
    socket
        .send(Message::Pong(b"openholdem".as_slice().into()))
        .await?;
    probe::invalid_roundtrip(&mut socket).await?;
    harness.clock.0.store(1_086_400, Ordering::SeqCst);

    assert!(!lease.is_valid());
    socket
        .send(Message::Pong(b"openholdem".as_slice().into()))
        .await?;
    support::closed(&mut socket).await?;
    harness.close().await
}
