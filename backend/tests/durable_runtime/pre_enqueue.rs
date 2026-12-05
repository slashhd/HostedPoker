use super::{
    fixture::{COMPLETED_AT, Harness, Result},
    hooks::Gate,
};
use openholdem_backend::{
    db::persistence::{ReliableCompletion, WriteStage},
    protocol::dto::views::Phase,
    ws::{nlhe::NlheAdapter, runtime::RuntimeError},
};
use std::sync::atomic::Ordering;
use std::{future::Future, task::Poll};

#[tokio::test]
async fn shutdown_reports_completed_hand_when_settlement_clock_fails_before_enqueue() -> Result {
    let gate = Gate::at(WriteStage::BeforeCommit);
    let mut harness = Harness::new(gate.clone()).await?;
    let hand = harness.hand(None).await?;
    let other = harness.hand(None).await?;
    harness.clock.0.store(u64::MAX, Ordering::SeqCst);
    hand.fold().await?;
    let failed = hand
        .created
        .actor
        .snapshot::<NlheAdapter>(&hand.created.admission.handle)
        .await?;
    assert_eq!(failed.phase, Phase::PersistenceFailed {});
    assert!(failed.view.last_result.is_none());

    harness.clock.0.store(COMPLETED_AT, Ordering::SeqCst);
    other.fold().await?;
    gate.entered().await?;
    let mut drain = Box::pin(harness.owner.shutdown());
    std::future::poll_fn(|context| {
        assert!(matches!(drain.as_mut().poll(context), Poll::Pending));
        Poll::Ready(())
    })
    .await;
    gate.release.add_permits(1);
    for shutdown in [drain.await, harness.owner.shutdown().await] {
        match shutdown {
            Err(RuntimeError::UnresolvedUnfrozen { outcomes, frozen }) => {
                assert_eq!(frozen.len(), 0);
                assert_eq!(outcomes.len(), 1);
                let completion = outcomes.first().ok_or("unfrozen outcome")?;
                assert_eq!(completion.room, hand.created.admission.handle.identity());
                assert_eq!(completion.outcome.hand_id(), hand.id);
            }
            other => return Err(format!("lost pre-enqueue completion: {other:?}").into()),
        }
    }
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM completed_hands")
        .fetch_one(harness.fixture.database.pool())
        .await?;
    assert_eq!(count, 1);
    match harness.close().await {
        Err(_) => Ok(()),
        Ok(()) => Err("expected unresolved completion during cleanup".into()),
    }
}

#[tokio::test]
async fn retry_freezes_previously_unfrozen_completion_and_clears_shutdown_residue() -> Result {
    let mut harness = Harness::new(ReliableCompletion).await?;
    let mut hand = harness.hand(None).await?;
    harness.clock.0.store(u64::MAX, Ordering::SeqCst);
    hand.fold().await?;
    let failed = hand
        .created
        .actor
        .snapshot::<NlheAdapter>(&hand.created.admission.handle)
        .await?;
    assert_eq!(failed.phase, Phase::PersistenceFailed {});
    harness.clock.0.store(COMPLETED_AT + 100, Ordering::SeqCst);

    hand.created
        .actor
        .resume(&hand.created.admission.handle)
        .await?;

    let completed = hand.completed().await?;
    assert_eq!(completed.last_result.ok_or("result")?.hand_id.0, hand.id);
    let stored: i64 = sqlx::query_scalar("SELECT completed_at FROM completed_hands")
        .fetch_one(harness.fixture.database.pool())
        .await?;
    assert_eq!(stored, i64::try_from(COMPLETED_AT + 100)?);
    harness.close().await
}
