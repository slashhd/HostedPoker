use super::{
    fixture::{COMPLETED_AT, Harness, Result},
    hooks::{Ambiguous, Gate},
};
use crate::socket;
use openholdem_backend::{
    db::persistence::WriteStage,
    protocol::{dto::views::Phase, events::ServerMessage},
    ws::nlhe::NlheAdapter,
};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[tokio::test]
async fn sqlite_commit_needs_definite_receipt_before_awards_and_close() -> Result {
    let gate = Gate::at(WriteStage::AfterCommit);
    let mut harness = Harness::new(gate.clone()).await?;
    let mut hand = harness.hand(Some("durable_player")).await?;
    let identity = hand.created.admission.handle.identity();

    hand.fold().await?;
    gate.entered().await?;
    let pending = hand
        .created
        .actor
        .snapshot::<NlheAdapter>(&hand.created.admission.handle)
        .await?;
    assert!(pending.settling && pending.view.last_result.is_none());
    let stored: (String, String, i64) = sqlx::query_as(
        "SELECT room_id, incarnation_id, completed_at FROM completed_hands WHERE hand_id = ?",
    )
    .bind(hand.id.to_string())
    .fetch_one(harness.fixture.database.pool())
    .await?;
    assert_eq!(
        stored,
        (
            identity.room_id.to_string(),
            identity.incarnation_id.to_string(),
            i64::try_from(COMPLETED_AT)?
        )
    );
    let played: i64 = sqlx::query_scalar("SELECT hands_played FROM user_stats")
        .fetch_one(harness.fixture.database.pool())
        .await?;
    assert_eq!(played, 1);
    hand.created
        .actor
        .request_close(&hand.created.admission.handle)
        .await?;
    let pending_close = hand
        .created
        .actor
        .snapshot::<NlheAdapter>(&hand.created.admission.handle)
        .await?;
    assert!(pending_close.settling && pending_close.view.last_result.is_none());

    gate.release.add_permits(1);
    let completed = hand.completed().await?;
    assert_eq!(
        completed.last_result.ok_or("committed awards")?.hand_id.0,
        hand.id
    );
    assert!(matches!(
        socket::receive(&mut hand.socket).await?,
        ServerMessage::RoomClosed { .. }
    ));
    harness.close().await
}

#[tokio::test]
async fn exhausted_ambiguous_ack_resumes_original_metadata_without_duplicate_stats() -> Result {
    let failure = Arc::new(AtomicBool::new(true));
    let mut harness = Harness::new(Ambiguous(Arc::clone(&failure))).await?;
    let mut hand = harness.hand(Some("retry_player")).await?;
    hand.fold().await?;
    let failed = hand.phase(Phase::PersistenceFailed {}).await?;
    assert!(failed.last_result.is_none());
    harness.clock.0.store(COMPLETED_AT + 500, Ordering::SeqCst);
    failure.store(false, Ordering::SeqCst);

    hand.created
        .actor
        .resume(&hand.created.admission.handle)
        .await?;

    let completed = hand.completed().await?;
    assert_eq!(
        completed.last_result.ok_or("committed result")?.hand_id.0,
        hand.id
    );
    let stored: (i64, i64, i64) = sqlx::query_as("SELECT (SELECT COUNT(*) FROM completed_hands), (SELECT completed_at FROM completed_hands), (SELECT hands_played FROM user_stats)")
        .fetch_one(harness.fixture.database.pool()).await?;
    assert_eq!(stored, (1, i64::try_from(COMPLETED_AT)?, 1));
    harness.close().await
}
