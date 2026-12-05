use super::{
    fixture::{Harness, Result},
    hooks::Gate,
};
use openholdem_backend::{
    db::persistence::WriteStage, protocol::dto::views::Phase, ws::nlhe::NlheAdapter,
};

#[tokio::test]
async fn pending_hand_publishes_completed_result_only_after_sqlite_commit() -> Result {
    let gate = Gate::at(WriteStage::BeforeCommit);
    let mut harness = Harness::new(gate.clone()).await?;
    let mut hand = harness.hand(Some("before_commit_player")).await?;

    hand.fold().await?;
    gate.entered().await?;

    let pending = hand.phase(Phase::Settling {}).await?;
    assert!(pending.last_result.is_none());
    let snapshot = hand
        .created
        .actor
        .snapshot::<NlheAdapter>(&hand.created.admission.handle)
        .await?;
    assert!(snapshot.settling);
    assert!(snapshot.view.last_result.is_none());
    let visible: (i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM completed_hands), \
         (SELECT COUNT(*) FROM hand_results), \
         (SELECT COALESCE(SUM(hands_played), 0) FROM user_stats)",
    )
    .fetch_one(harness.fixture.database.pool())
    .await?;
    assert_eq!(visible, (0, 0, 0));

    gate.release.add_permits(1);
    let completed = hand.completed().await?;
    assert_eq!(
        completed.last_result.ok_or("committed result")?.hand_id.0,
        hand.id
    );
    let stored: (String, i64, i64) = sqlx::query_as(
        "SELECT hand_id, (SELECT COUNT(*) FROM hand_results), \
         (SELECT hands_played FROM user_stats) FROM completed_hands",
    )
    .fetch_one(harness.fixture.database.pool())
    .await?;
    assert_eq!(stored, (hand.id.to_string(), 1, 1));
    harness.close().await
}
