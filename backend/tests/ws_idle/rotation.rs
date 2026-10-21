use super::{
    probe, rooms,
    support::{self, Harness},
};
use futures_util::SinkExt;
use openholdem_backend::auth::{AuthError, Mutation};
use std::{future::Future, sync::atomic::Ordering, task::Poll};
use tokio_tungstenite::tungstenite::Message;

async fn rotate_race(logout: bool, rotation_first: bool) -> rooms::TestResult {
    let mut harness = Harness::new().await?;
    let token = harness.fixture.register("IdleUnseated").await?;
    let lease = harness.fixture.service.authenticate(token.clone()).await?;
    let mut request = harness.request(0)?;
    request.headers_mut().insert(
        "cookie",
        format!("__Host-openholdem={}", token.expose()).parse()?,
    );
    let (mut socket, response) = tokio_tungstenite::connect_async(request).await?;
    assert_eq!(response.status(), 101);
    support::hello(&mut socket, &token).await?;
    probe::invalid_roundtrip(&mut socket).await?;
    probe::invalid_roundtrip(&mut socket).await?;
    probe::fence(&harness).await?;
    let lock = harness
        .fixture
        .database
        .pool()
        .begin_with("BEGIN IMMEDIATE")
        .await?;
    harness.clock.0.store(1_043_199, Ordering::SeqCst);
    let mut mutation = rooms::logout(&token)?;
    if !logout {
        mutation.mutation = Mutation::Guest;
    }
    let auth = harness.fixture.service.clone();
    let rotation = async move { auth.mutate(mutation).await };
    tokio::pin!(rotation);

    if rotation_first {
        submit(rotation.as_mut()).await;
    }
    socket
        .send(Message::Pong(b"openholdem".as_slice().into()))
        .await?;
    probe::invalid_roundtrip(&mut socket).await?;
    probe::invalid_roundtrip(&mut socket).await?;
    if !rotation_first {
        submit(rotation.as_mut()).await;
    }
    lock.rollback().await?;
    let replacement = rotation.await?;
    probe::fence(&harness).await?;

    assert!(!lease.is_valid());
    support::closed(&mut socket).await?;
    assert!(matches!(
        harness.fixture.service.authenticate(token).await,
        Err(AuthError::Session)
    ));
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM sessions")
        .fetch_one(harness.fixture.database.pool())
        .await?;
    assert_eq!(
        count, 1,
        "only the unrelated seated owner's durable session remains"
    );
    assert_eq!(replacement.principal.is_none(), logout);
    harness.close().await
}

async fn submit<F: Future>(mut future: std::pin::Pin<&mut F>) {
    std::future::poll_fn(|context| {
        assert!(future.as_mut().poll(context).is_pending());
        Poll::Ready(())
    })
    .await;
}

#[tokio::test]
async fn logout_after_pending_refresh_never_revives_old_token() -> rooms::TestResult {
    rotate_race(true, false).await
}

#[tokio::test]
async fn logout_before_pending_refresh_never_revives_old_token() -> rooms::TestResult {
    rotate_race(true, true).await
}

#[tokio::test]
async fn rotation_after_pending_refresh_never_revives_old_token() -> rooms::TestResult {
    rotate_race(false, false).await
}

#[tokio::test]
async fn rotation_before_pending_refresh_never_revives_old_token() -> rooms::TestResult {
    rotate_race(false, true).await
}
