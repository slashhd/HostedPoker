use super::{CommitReceipt, CommitStatus, CompletionHooks, WriteError, WriteStage};
use crate::db::{
    Database,
    hands::{FrozenHand, RegisteredResult},
    stats,
};
use sqlx::SqliteConnection;

pub(super) async fn commit(
    database: &Database,
    hand: &FrozenHand,
    hooks: &impl CompletionHooks,
) -> Result<CommitReceipt, WriteError> {
    let mut transaction = database.pool().begin_with("BEGIN IMMEDIATE").await?;
    let metadata = hand.metadata();
    let identity = hand.identity();
    let inserted = sqlx::query("INSERT INTO completed_hands (hand_id, room_id, incarnation_id, completed_at, payload_hash) VALUES (?, ?, ?, ?, ?) ON CONFLICT(hand_id) DO NOTHING")
        .bind(identity.hand_id().to_string())
        .bind(metadata.room_id.to_string()).bind(metadata.incarnation_id.0.to_string())
        .bind(metadata.completed_at.seconds()).bind(identity.payload_hash().as_bytes().as_slice())
        .execute(&mut *transaction).await?.rows_affected();
    let status = if inserted == 0 {
        reconcile(&mut transaction, hand).await?;
        CommitStatus::AlreadyCommitted
    } else {
        hooks.reach(WriteStage::MarkerInserted).await?;
        for (user_id, result) in &hand.results {
            sqlx::query("INSERT INTO hand_results (hand_id, user_id, start_stack, end_stack, net_delta, unmatched_refund, awards, won, showdown_played, showdown_won) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)")
                .bind(identity.hand_id().to_string()).bind(&result.user_id)
                .bind(result.start_stack).bind(result.end_stack).bind(result.net_delta)
                .bind(result.unmatched_refund).bind(result.awards).bind(result.won)
                .bind(result.showdown_played).bind(result.showdown_won)
                .execute(&mut *transaction).await?;
            hooks.reach(WriteStage::ResultInserted(*user_id)).await?;
        }
        for (user_id, result) in &hand.results {
            stats::apply(&mut transaction, result).await?;
            hooks.reach(WriteStage::AggregateUpdated(*user_id)).await?;
        }
        CommitStatus::Committed
    };
    hooks.reach(WriteStage::BeforeCommit).await?;
    transaction.commit().await?;
    hooks.reach(WriteStage::AfterCommit).await?;
    Ok(CommitReceipt {
        identity,
        metadata,
        status,
    })
}

async fn reconcile(connection: &mut SqliteConnection, hand: &FrozenHand) -> Result<(), WriteError> {
    let metadata = hand.metadata();
    let key = hand.identity().hand_id().to_string();
    let marker: (String, String, i64, Vec<u8>) = sqlx::query_as("SELECT room_id, incarnation_id, completed_at, payload_hash FROM completed_hands WHERE hand_id = ?")
        .bind(&key).fetch_one(&mut *connection).await?;
    if marker.0 != metadata.room_id.to_string()
        || marker.1 != metadata.incarnation_id.0.to_string()
        || marker.2 != metadata.completed_at.seconds()
        || marker.3 != hand.identity().payload_hash().as_bytes()
    {
        return Err(WriteError::Conflict);
    }
    let stored: Vec<RegisteredResult> = sqlx::query_as("SELECT user_id, start_stack, end_stack, net_delta, unmatched_refund, awards, won, showdown_played, showdown_won FROM hand_results WHERE hand_id = ? ORDER BY user_id")
        .bind(&key).fetch_all(&mut *connection).await?;
    if stored.len() != hand.results.len()
        || !stored.iter().eq(hand.results.iter().map(|(_, row)| row))
    {
        return Err(WriteError::Conflict);
    }
    let complete: i64 = sqlx::query_scalar("SELECT count(*) FROM hand_results r JOIN user_stats s USING(user_id) WHERE r.hand_id = ? AND s.hands_played >= 1 AND s.hands_won >= r.won AND s.showdowns_played >= r.showdown_played AND s.showdowns_won >= r.showdown_won AND s.chips_won >= max(r.net_delta, 0) AND s.chips_lost >= max(-r.net_delta, 0)")
        .bind(key).fetch_one(connection).await?;
    if usize::try_from(complete).map_err(|_| WriteError::CorruptRecord)? != hand.results.len() {
        return Err(WriteError::Conflict);
    }
    Ok(())
}
