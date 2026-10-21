use super::{
    probe, rooms,
    support::{self, Harness},
};
use futures_util::SinkExt;
use std::{future::Future, sync::atomic::Ordering, task::Poll, time::Duration};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_tungstenite::tungstenite::Message;

async fn blocked_proof(harness: &Harness, cancel: bool) -> rooms::TestResult {
    let lease = harness
        .fixture
        .service
        .authenticate(harness.tokens[0].clone())
        .await?;
    let mut socket = harness.connect(0).await?;
    support::hello(&mut socket, &harness.tokens[0]).await?;
    probe::settle(harness, &mut socket).await?;
    harness.actor.start(&harness.members[0]).await?;
    let started = support::update(&mut socket).await?;
    assert_eq!(started.recipient.own_cards.len(), 2);
    sqlx::query("CREATE TABLE idle_touch_audit (seen INTEGER NOT NULL)")
        .execute(harness.fixture.database.pool())
        .await?;
    sqlx::query("CREATE TRIGGER audit_idle_touch AFTER UPDATE OF last_seen_at ON sessions BEGIN INSERT INTO idle_touch_audit(seen) VALUES (NEW.last_seen_at); END")
        .execute(harness.fixture.database.pool()).await?;
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(6)).await;
    tokio::time::resume();
    let lock = harness
        .fixture
        .database
        .pool()
        .begin_with("BEGIN IMMEDIATE")
        .await?;
    harness.clock.0.store(1_043_199, Ordering::SeqCst);

    let snapshot = tokio::time::timeout(Duration::from_secs(1), async {
        let view = support::subscribe(&mut socket, harness.identity()).await?;
        assert_eq!(view.recipient.own_cards, started.recipient.own_cards);
        support::subscribe(&mut socket, harness.identity()).await?;
        Ok::<(), Box<dyn std::error::Error>>(())
    })
    .await
    .map_err(|error| error.to_string())
    .and_then(|result| result.map_err(|error| error.to_string()));
    for _ in 0..4 {
        socket
            .send(Message::Pong(b"openholdem".as_slice().into()))
            .await?;
    }
    probe::invalid_roundtrip(&mut socket).await?;
    probe::invalid_roundtrip(&mut socket).await?;
    let auth = harness.fixture.service.session(None, rooms::address(501));
    tokio::pin!(auth);
    std::future::poll_fn(|context| {
        assert!(auth.as_mut().poll(context).is_pending());
        Poll::Ready(())
    })
    .await;
    let pending = tokio::time::timeout(Duration::from_millis(50), &mut auth)
        .await
        .is_err();
    let before_release = probe::metadata(harness).await?;
    if cancel {
        probe::disconnect(&mut socket).await?;
    }
    lock.rollback().await?;
    auth.await?;
    probe::fence(harness).await?;
    let touches: i64 = sqlx::query_scalar("SELECT count(*) FROM idle_touch_audit")
        .fetch_one(harness.fixture.database.pool())
        .await?;
    snapshot.map_err(std::io::Error::other)?;
    assert!(
        pending,
        "auth owner must actually be blocked behind the socket touch"
    );
    assert_eq!(before_release, (1_000_000, 1_043_200, 1_604_800));
    assert!(
        (1..=2).contains(&touches),
        "in-flight activity must coalesce, got {touches} touches"
    );
    assert_eq!(
        probe::metadata(harness).await?,
        (1_043_199, 1_086_399, 1_604_800)
    );
    harness.clock.0.store(1_043_201, Ordering::SeqCst);
    assert!(lease.is_valid());
    if !cancel {
        tokio::time::pause();
        tokio::time::advance(Duration::from_secs(3)).await;
        tokio::time::resume();
        probe::settle(harness, &mut socket).await?;
        probe::disconnect(&mut socket).await?;
    }
    eprintln!(
        "BEGIN IMMEDIATE: authorized private WS snapshots <1s while auth fence pending50ms; before_release={before_release:?}; durable_touch_after_release=true; requester_cancelled={cancel}; coalesced_touches={touches}"
    );
    Ok(())
}

#[tokio::test]
async fn sqlite_blocked_touch_does_not_block_authorized_socket_snapshots() -> rooms::TestResult {
    let mut harness = Harness::new().await?;
    blocked_proof(&harness, false).await?;
    harness.close().await
}

#[tokio::test]
async fn accepted_touch_finishes_safely_after_socket_requester_cancels() -> rooms::TestResult {
    let mut harness = Harness::new().await?;
    blocked_proof(&harness, true).await?;
    harness.close().await
}

#[tokio::test]
async fn public_http_and_private_registered_socket_clock_proof() -> rooms::TestResult {
    let mut harness = Harness::new().await?;
    let mut http = tokio::net::TcpStream::connect(harness.address).await?;
    http.write_all(
        b"GET /api/v1/session HTTP/1.1\r\nHost: poker.example\r\nConnection: close\r\n\r\n",
    )
    .await?;
    let mut response = String::new();
    tokio::time::timeout(Duration::from_secs(2), http.read_to_string(&mut response)).await??;
    assert!(response.starts_with("HTTP/1.1 200"));
    eprintln!(
        "MAIN http://{} GET /api/v1/session without cookie ->200 bootstrap only; WS /ws Origin=https://poker.example protocol=openholdem.v1 Cookie=[REDACTED] ->101; hello csrf=[REDACTED]",
        harness.address
    );
    let result = super::storage_failure::busy_proof(&mut harness).await;
    drop(harness);
    result?;
    eprintln!(
        "MAIN cleanup: socket closed, actor/server cancelled and joined, AuthRuntime shutdown awaited, SQLite pool closed; temp directory removed by fixture Drop"
    );
    Ok(())
}

#[tokio::test]
async fn repeated_socket_close_releases_renewal_and_connection_budget() -> rooms::TestResult {
    let mut harness = Harness::new().await?;
    for round in 0..6 {
        tokio::time::pause();
        tokio::time::advance(Duration::from_secs(3)).await;
        tokio::time::resume();
        let mut socket = harness.connect(0).await?;
        support::hello(&mut socket, &harness.tokens[0]).await?;
        harness.clock.0.store(1_000_000 + round, Ordering::SeqCst);
        probe::settle(&harness, &mut socket).await?;
        probe::disconnect(&mut socket).await?;
    }
    probe::fence(&harness).await?;
    harness.close().await
}
