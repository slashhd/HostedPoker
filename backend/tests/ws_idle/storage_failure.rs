use super::{
    probe, rooms,
    support::{self, Harness},
};
use std::{sync::atomic::Ordering, time::Duration};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::test]
async fn actual_busy_timeout_preserves_known_leases_and_recovers() -> rooms::TestResult {
    let mut harness = Harness::new().await?;
    let result = busy_proof(&mut harness).await;
    drop(harness);
    result
}

pub async fn busy_proof(harness: &mut Harness) -> rooms::TestResult {
    let lease = harness
        .fixture
        .service
        .authenticate(harness.tokens[0].clone())
        .await?;
    let guest = harness
        .fixture
        .service
        .authenticate(harness.tokens[1].clone())
        .await?;
    let mut socket = harness.connect(0).await?;
    support::hello(&mut socket, &harness.tokens[0]).await?;
    probe::settle(harness, &mut socket).await?;
    let busy_timeout: i64 = sqlx::query_scalar("PRAGMA busy_timeout")
        .fetch_one(harness.fixture.database.pool())
        .await?;
    let lock = harness
        .fixture
        .database
        .pool()
        .begin_with("BEGIN IMMEDIATE")
        .await?;
    harness.clock.0.store(1_000_100, Ordering::SeqCst);

    let started = std::time::Instant::now();
    let pending_snapshot = tokio::time::timeout(
        Duration::from_secs(1),
        support::subscribe(&mut socket, harness.identity()),
    )
    .await
    .is_ok_and(|result| result.is_ok());
    probe::invalid_roundtrip(&mut socket).await?;
    let fence = tokio::time::timeout(Duration::from_secs(12), probe::fence(harness))
        .await?
        .is_ok();
    let elapsed = started.elapsed();
    let before = probe::metadata(harness).await?;
    let valid = (lease.is_valid(), guest.is_valid());
    eprintln!(
        "retained BEGIN IMMEDIATE completion: fence_ok={} original_valid={} guest_valid={} metadata={before:?} busy_timeout_ms={busy_timeout} elapsed_ms={}",
        fence,
        valid.0,
        valid.1,
        elapsed.as_millis()
    );
    let snapshot = tokio::time::timeout(
        Duration::from_secs(1),
        support::subscribe(&mut socket, harness.identity()),
    )
    .await;
    let responsive = matches!(snapshot, Ok(Ok(_)));
    drop(snapshot);
    let second_fence = if responsive {
        probe::fence(harness).await.is_ok()
    } else {
        false
    };
    let still_unchanged = probe::metadata(harness).await?;
    lock.rollback().await?;
    let recovered = if responsive {
        probe::settle(harness, &mut socket).await?;
        Some(probe::metadata(harness).await?)
    } else {
        None
    };
    drop(socket);
    harness.close().await?;

    assert_eq!(busy_timeout, 5_000);
    assert!(pending_snapshot);
    assert!(
        elapsed >= Duration::from_secs(5),
        "must observe actual five-second SQLite busy timeout"
    );
    assert_eq!(before, (1_000_000, 1_043_200, 1_604_800));
    assert!(fence, "maintenance failure must not stop the auth owner");
    assert_eq!(
        valid,
        (true, true),
        "known unexpired authority must survive failed maintenance"
    );
    assert!(
        responsive,
        "registered snapshots must remain responsive AFTER failed UPDATE while lock remains held"
    );
    assert!(second_fence);
    assert_eq!(still_unchanged, before);
    assert_eq!(recovered, Some((1_000_100, 1_043_300, 1_604_800)));
    eprintln!(
        "BUSY recovery: snapshots <1s after failed UPDATE while lock held; second failed UPDATE leaves metadata unchanged; new activity after rollback renews to1000100/1043300/1604800; all owned runtime resources closed"
    );
    Ok(())
}

#[tokio::test]
async fn continuing_busy_failure_expires_at_original_deadline_without_resurrection()
-> rooms::TestResult {
    let mut harness = Harness::new().await?;
    let lease = harness
        .fixture
        .service
        .authenticate(harness.tokens[0].clone())
        .await?;
    let guest = harness
        .fixture
        .service
        .authenticate(harness.tokens[1].clone())
        .await?;
    let mut socket = harness.connect(0).await?;
    support::hello(&mut socket, &harness.tokens[0]).await?;
    probe::settle(&harness, &mut socket).await?;
    let lock = harness
        .fixture
        .database
        .pool()
        .begin_with("BEGIN IMMEDIATE")
        .await?;
    harness.clock.0.store(1_043_199, Ordering::SeqCst);

    support::subscribe(&mut socket, harness.identity()).await?;
    probe::invalid_roundtrip(&mut socket).await?;
    let fence = probe::fence(&harness).await;
    let before = probe::metadata(&harness).await?;
    let valid_before = lease.is_valid();
    harness.clock.0.store(1_043_200, Ordering::SeqCst);
    let expired = !lease.is_valid();
    let rejected = harness
        .fixture
        .service
        .authenticate(harness.tokens[0].clone())
        .await;
    let closed = support::closed(&mut socket).await;
    lock.rollback().await?;
    let rejected_after = harness
        .fixture
        .service
        .authenticate(harness.tokens[0].clone())
        .await;
    let unchanged = probe::metadata(&harness).await?;
    let guest_valid = guest.is_valid();
    drop(socket);
    harness.close().await?;
    drop(harness);

    assert!(fence.is_ok());
    assert!(valid_before);
    assert!(expired);
    assert!(closed.is_ok());
    assert!(matches!(
        rejected,
        Err(openholdem_backend::auth::AuthError::Session)
    ));
    assert!(matches!(
        rejected_after,
        Err(openholdem_backend::auth::AuthError::Session)
    ));
    assert!(guest_valid);
    assert_eq!(before, (1_000_000, 1_043_200, 1_604_800));
    assert_eq!(unchanged, before);
    eprintln!(
        "BUSY expiry: valid1043199, invalid1043200, socket closed, cookie rejected before/after rollback, unrelated guest valid; durable metadata unchanged"
    );
    Ok(())
}

#[tokio::test]
async fn readonly_metadata_write_denies_new_authentication_without_poisoning_known_authority()
-> rooms::TestResult {
    let mut harness = Harness::new().await?;
    let lease = harness
        .fixture
        .service
        .authenticate(harness.tokens[0].clone())
        .await?;
    let guest = harness
        .fixture
        .service
        .authenticate(harness.tokens[1].clone())
        .await?;
    let mut connections = Vec::new();
    for _ in 0..4 {
        let mut connection = harness.fixture.database.pool().acquire().await?;
        sqlx::query("PRAGMA query_only=ON")
            .execute(&mut *connection)
            .await?;
        connections.push(connection);
    }
    drop(connections);
    harness.clock.0.store(1_000_100, Ordering::SeqCst);

    let denied = harness
        .fixture
        .service
        .authenticate(harness.tokens[0].clone())
        .await;
    let current_denied = harness
        .fixture
        .service
        .session(Some(harness.tokens[0].clone()), rooms::address(502))
        .await;
    let mut http = tokio::net::TcpStream::connect(harness.address).await?;
    let request = format!(
        "GET /api/v1/session HTTP/1.1\r\nHost: poker.example\r\nCookie: __Host-openholdem={}\r\nConnection: close\r\n\r\n",
        harness.tokens[0].expose()
    );
    http.write_all(request.as_bytes()).await?;
    let mut response = String::new();
    tokio::time::timeout(Duration::from_secs(2), http.read_to_string(&mut response)).await??;
    let upgrade = tokio_tungstenite::connect_async(harness.request(0)?).await;
    let owner = probe::fence(&harness).await;
    let valid = (lease.is_valid(), guest.is_valid());
    let unchanged = probe::metadata(&harness).await?;
    harness.close().await?;
    drop(harness);

    assert!(matches!(
        denied,
        Err(openholdem_backend::auth::AuthError::MaintenanceUnavailable)
    ));
    assert!(matches!(
        current_denied,
        Err(openholdem_backend::auth::AuthError::MaintenanceUnavailable)
    ));
    assert!(owner.is_ok());
    assert!(response.starts_with("HTTP/1.1 503"));
    assert!(!response.to_ascii_lowercase().contains("set-cookie:"));
    assert!(
        matches!(upgrade, Err(tokio_tungstenite::tungstenite::Error::Http(response)) if response.status() == 503)
    );
    assert_eq!(valid, (true, true));
    assert_eq!(unchanged, (1_000_000, 1_043_200, 1_604_800));
    eprintln!(
        "SQLITE_READONLY: authentication/current-session denied with MaintenanceUnavailable; actual HTTP session and WS upgrade return503, no Set-Cookie; no new lease/bootstrap fallback; known leases valid, durable metadata unchanged"
    );
    Ok(())
}
