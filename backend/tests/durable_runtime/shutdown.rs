use super::{
    fixture::{Harness, Result},
    hooks::{Gate, Reject},
};
use openholdem_backend::{
    db::persistence::WriteStage, protocol::dto::views::Phase, ws::runtime::RuntimeError,
};
use std::{future::Future, task::Poll, time::Duration};

#[tokio::test]
async fn shutdown_drains_writer_owned_and_ingress_queued_hands_after_actors_stop() -> Result {
    let gate = Gate::at(WriteStage::BeforeCommit);
    let mut harness = Harness::new(gate.clone()).await?;
    let first = harness.hand(None).await?;
    let second = harness.hand(None).await?;
    let token = harness.fixture.guest().await?;
    first.fold().await?;
    gate.entered().await?;
    second.fold().await?;

    let mut drain = Box::pin(harness.owner.shutdown());
    std::future::poll_fn(|context| {
        assert!(matches!(drain.as_mut().poll(context), Poll::Pending));
        Poll::Ready(())
    })
    .await;
    assert!(matches!(
        harness
            .service
            .create(
                harness.fixture.context(&token),
                crate::rooms::creation("Stopped", 2)?
            )
            .await,
        Err(RuntimeError::Stopped)
    ));
    gate.release.add_permits(2);
    assert!(
        tokio::time::timeout(Duration::from_secs(5), drain)
            .await??
            .is_empty()
    );

    let ids: Vec<String> =
        sqlx::query_scalar("SELECT hand_id FROM completed_hands ORDER BY hand_id")
            .fetch_all(harness.fixture.database.pool())
            .await?;
    let mut expected = vec![first.id.to_string(), second.id.to_string()];
    expected.sort();
    assert_eq!(ids, expected);
    harness.close().await
}

#[tokio::test]
async fn shutdown_reports_failed_frozen_hand_even_after_failure_reached_live_actor() -> Result {
    let mut harness = Harness::new(Reject).await?;
    let mut hand = harness.hand(None).await?;
    hand.fold().await?;
    hand.phase(Phase::PersistenceFailed {}).await?;

    for _ in 0..2 {
        match harness.owner.shutdown().await {
            Err(RuntimeError::Unresolved(hands)) => {
                assert_eq!(hands.len(), 1);
                assert_eq!(
                    hands.first().ok_or("unresolved hand")?.identity().hand_id(),
                    hand.id
                );
            }
            other => return Err(format!("expected unresolved completion, got {other:?}").into()),
        }
    }
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM completed_hands")
        .fetch_one(harness.fixture.database.pool())
        .await?;
    assert_eq!(count, 0);
    match harness.close().await {
        Err(_) => Ok(()),
        Ok(()) => Err("expected unresolved completion during cleanup".into()),
    }
}

#[tokio::test]
async fn thirty_second_timeout_is_explicit_and_does_not_cancel_accepted_write() -> Result {
    let gate = Gate::at(WriteStage::BeforeCommit);
    let mut harness = Harness::new(gate.clone()).await?;
    let hand = harness.hand(None).await?;
    hand.fold().await?;
    gate.entered().await?;
    tokio::time::pause();
    let mut drain = Box::pin(harness.owner.shutdown());
    std::future::poll_fn(|context| {
        assert!(matches!(drain.as_mut().poll(context), Poll::Pending));
        Poll::Ready(())
    })
    .await;

    tokio::time::advance(Duration::from_secs(30)).await;
    assert!(matches!(drain.await, Err(RuntimeError::DrainTimeout)));
    tokio::time::resume();

    gate.release.add_permits(1);
    assert!(harness.owner.shutdown().await?.is_empty());
    let stored: String = sqlx::query_scalar("SELECT hand_id FROM completed_hands")
        .fetch_one(harness.fixture.database.pool())
        .await?;
    assert_eq!(stored, hand.id.to_string());
    harness.close().await
}

#[tokio::test]
async fn rejected_writer_admission_preserves_frozen_failure_for_shutdown() -> Result {
    let mut harness = Harness::new(openholdem_backend::db::persistence::ReliableCompletion).await?;
    let mut hand = harness.hand(None).await?;
    harness.writer.take().ok_or("writer")?.shutdown().await?;

    hand.fold().await?;
    let failed = hand.phase(Phase::PersistenceFailed {}).await?;

    assert!(failed.last_result.is_none());
    assert!(
        matches!(harness.owner.shutdown().await, Err(RuntimeError::Unresolved(hands)) if hands.len() == 1)
    );
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM completed_hands")
        .fetch_one(harness.fixture.database.pool())
        .await?;
    assert_eq!(count, 0);
    match harness.close().await {
        Err(_) => Ok(()),
        Ok(()) => Err("expected unresolved completion during cleanup".into()),
    }
}
