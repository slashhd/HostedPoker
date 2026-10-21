//! Registered socket activity must renew durable idle expiry without HTTP refreshes.

#[path = "support/database.rs"]
mod database;
#[path = "support/rooms.rs"]
mod rooms;
#[expect(
    dead_code,
    unused_imports,
    reason = "read-only shared socket fixture includes other transport helpers"
)]
#[path = "ws_security/support.rs"]
mod support;

#[path = "ws_idle/blocked.rs"]
mod blocked;
#[path = "ws_idle/capacity.rs"]
mod capacity;
#[path = "ws_idle/expiry.rs"]
mod expiry;
#[path = "ws_idle/fatal_storage.rs"]
mod fatal_storage;
#[path = "ws_idle/probe.rs"]
mod probe;
#[path = "ws_idle/rotation.rs"]
mod rotation;
#[path = "ws_idle/storage_failure.rs"]
mod storage_failure;

use std::sync::atomic::Ordering;
use support::{Harness, hello};

#[tokio::test]
async fn registered_commands_renew_original_lease_past_upgrade_idle_deadline() -> rooms::TestResult
{
    let mut harness = Harness::new().await?;
    let lease = harness
        .fixture
        .service
        .authenticate(harness.tokens[0].clone())
        .await?;
    let mut socket = harness.connect(0).await?;
    hello(&mut socket, &harness.tokens[0]).await?;
    harness.clock.0.store(1_043_199, Ordering::SeqCst);

    probe::settle(&harness, &mut socket).await?;
    harness.clock.0.store(1_043_201, Ordering::SeqCst);

    let survived = lease.is_valid();
    let metadata: (i64, i64, i64) =
        sqlx::query_as("SELECT last_seen_at, idle_expires_at, absolute_expires_at FROM sessions")
            .fetch_one(harness.fixture.database.pool())
            .await?;
    let (_, _, path): (i64, String, String) = sqlx::query_as("PRAGMA database_list")
        .fetch_one(harness.fixture.database.pool())
        .await?;
    socket.close(None).await?;
    harness.close().await?;
    eprintln!(
        "registered activity original_lease_valid={survived}; last_seen={} idle={} absolute={}",
        metadata.0, metadata.1, metadata.2
    );
    assert!(
        survived,
        "valid WS activity must keep the ORIGINAL lease valid past upgrade +12h"
    );
    assert_eq!(metadata, (1_043_199, 1_086_399, 1_604_800));
    let database = openholdem_backend::db::Database::open(std::path::Path::new(&path)).await?;
    let (auth, mut runtime) = openholdem_backend::auth::AuthRuntime::start(
        &database,
        probe::policy()?,
        harness.clock.clone(),
    )
    .await?;
    assert!(
        auth.authenticate(harness.tokens[0].clone())
            .await?
            .is_valid()
    );
    runtime.shutdown().await?;
    database.pool().close().await;
    drop(runtime);
    drop(auth);
    drop(database);
    drop(harness);
    Ok(())
}
