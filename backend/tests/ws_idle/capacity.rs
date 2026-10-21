use super::{
    probe, rooms,
    support::{self, Harness},
};
use futures_util::SinkExt;
use std::{future::Future, sync::atomic::Ordering, task::Poll, time::Duration};
use tokio_tungstenite::tungstenite::Message;

#[tokio::test]
async fn limited_renewal_keeps_only_known_lease_without_blocking_commands() -> rooms::TestResult {
    let mut harness = Harness::new().await?;
    let blocker_token = harness.fixture.register("IdleCapacityBlocker").await?;
    let auth = harness.fixture.service.clone();
    let lease = auth.authenticate(harness.tokens[0].clone()).await?;
    let mut socket = harness.connect(0).await?;
    support::hello(&mut socket, &harness.tokens[0]).await?;
    probe::settle(&harness, &mut socket).await?;
    probe::invalid_roundtrip(&mut socket).await?;
    probe::invalid_roundtrip(&mut socket).await?;
    probe::fence(&harness).await?;
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(6)).await;
    tokio::time::resume();
    let lock = harness
        .fixture
        .database
        .pool()
        .begin_with("BEGIN IMMEDIATE")
        .await?;
    let blocking_auth = auth.clone();
    let blocker = async move { blocking_auth.authenticate(blocker_token).await };
    tokio::pin!(blocker);
    std::future::poll_fn(|context| {
        assert!(blocker.as_mut().poll(context).is_pending());
        Poll::Ready(())
    })
    .await;
    assert!(
        tokio::time::timeout(Duration::from_millis(50), &mut blocker)
            .await
            .is_err()
    );
    let mut jobs = Vec::with_capacity(127);
    for address in 600..727 {
        let queued_auth = auth.clone();
        let mut job =
            Box::pin(async move { queued_auth.session(None, rooms::address(address)).await });
        std::future::poll_fn(|context| {
            assert!(
                job.as_mut().poll(context).is_pending(),
                "capacity before address {address}"
            );
            Poll::Ready(())
        })
        .await;
        jobs.push(job);
    }
    harness.clock.0.store(1_043_199, Ordering::SeqCst);

    support::subscribe(&mut socket, harness.identity()).await?;
    support::subscribe(&mut socket, harness.identity()).await?;
    harness.clock.0.store(1_043_200, Ordering::SeqCst);
    let expired = !lease.is_valid();
    let stored: (i64, i64) = sqlx::query_as("SELECT last_seen_at, idle_expires_at FROM sessions JOIN users USING(user_id) WHERE username = 'socketowner'")
        .fetch_one(harness.fixture.database.pool()).await?;
    socket
        .send(Message::Pong(b"openholdem".as_slice().into()))
        .await?;
    support::closed(&mut socket).await?;
    lock.rollback().await?;
    blocker.await?;
    for job in jobs {
        job.await?;
    }

    assert!(
        expired,
        "Limited renewal must not extend known socket authority"
    );
    assert_eq!(stored, (1_000_000, 1_043_200));
    assert!(matches!(
        auth.authenticate(harness.tokens[0].clone()).await,
        Err(openholdem_backend::auth::AuthError::Session)
    ));
    drop(auth);
    harness.close().await
}
