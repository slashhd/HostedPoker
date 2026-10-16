//! Completed-hand transactions exercised against a real file-backed SQLite database.

#[path = "support/database.rs"]
mod database_support;
#[path = "support/completions.rs"]
mod support;
use database_support::TemporaryDatabase;
use openholdem_backend::db::{
    Database,
    hands::FrozenHand,
    persistence::{CommitStatus, PersistenceCoordinator, WriteError, WriteStage},
    stats,
};
use std::sync::{Arc, atomic::Ordering};
use support::{Fault, TestResult, metadata, mixed, mixed_outcome, seed, totals, user};

#[path = "completed_results/coordinator.rs"]
mod coordinator;
#[path = "completed_results/edges.rs"]
mod edges;

#[tokio::test]
async fn atomic_results_and_ambiguous_commit_retry_apply_once() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    seed(&database).await?;
    let hand = mixed(1000)?;
    let fault = Fault {
        ambiguous: true,
        ..Fault::at(WriteStage::AfterCommit)
    };
    let writer = PersistenceCoordinator::with_hooks(database.clone(), fault.clone());

    let receipt = writer
        .client()
        .try_submit(Arc::clone(&hand))?
        .wait()
        .await?;

    assert_eq!(receipt.status(), CommitStatus::AlreadyCommitted);
    assert_eq!(receipt.identity(), hand.identity());
    assert_eq!(receipt.metadata(), hand.metadata());
    assert_eq!(fault.visits.load(Ordering::SeqCst), 2);
    assert_eq!(totals(&database).await?, (1, 4, 4));
    for (number, wins, showdowns, won, lost) in [
        (1, 1, 1, 0, 30),
        (2, 1, 1, 80, 0),
        (3, 0, 0, 0, 0),
        (4, 0, 0, 0, 50),
    ] {
        let stats = stats::read(&database, user(number))
            .await?
            .ok_or("missing registered stats")?;
        assert_eq!(
            (
                stats.hands_played.value(),
                stats.hands_won.value(),
                stats.showdowns_played.value(),
                stats.showdowns_won.value(),
                stats.chips_won.value(),
                stats.chips_lost.value()
            ),
            (1, wins, showdowns, wins, won, lost)
        );
    }
    assert!(stats::read(&database, user(5)).await?.is_none());
    writer.shutdown().await?;
    database.pool().close().await;
    let reopened = Database::open(&temporary.path()).await?;
    assert_eq!(totals(&reopened).await?, (1, 4, 4));
    reopened.pool().close().await;
    Ok(())
}

#[tokio::test]
async fn rollback_conflicting_hash_and_partial_participants_are_rejected() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    seed(&database).await?;
    let hand = mixed(1000)?;
    let failing = PersistenceCoordinator::with_hooks(
        database.clone(),
        Fault::at(WriteStage::AggregateUpdated(user(2))),
    );
    let failed = failing.client().try_submit(Arc::clone(&hand))?.wait().await;
    assert!(
        matches!(failed, Err(failure) if matches!(failure.cause, WriteError::InjectedFailure) && failure.attempts == 1)
    );
    failing.shutdown().await?;
    assert_eq!(totals(&database).await?, (0, 0, 0));
    let writer = PersistenceCoordinator::start(database.clone());
    writer
        .client()
        .try_submit(Arc::clone(&hand))?
        .wait()
        .await?;

    sqlx::query("UPDATE completed_hands SET payload_hash = zeroblob(32)")
        .execute(database.pool())
        .await?;
    let conflict = writer.client().try_submit(Arc::clone(&hand))?.wait().await;
    assert!(
        matches!(conflict, Err(failure) if matches!(failure.cause, WriteError::Conflict) && failure.attempts == 1)
    );
    sqlx::query("UPDATE completed_hands SET payload_hash = ?")
        .bind(hand.identity().payload_hash().as_bytes().as_slice())
        .execute(database.pool())
        .await?;
    sqlx::query("DELETE FROM hand_results WHERE user_id = ?")
        .bind(user(3).to_string())
        .execute(database.pool())
        .await?;
    let partial = writer.client().try_submit(hand)?.wait().await;

    assert!(matches!(partial, Err(failure) if matches!(failure.cause, WriteError::Conflict)));
    assert_eq!(totals(&database).await?, (1, 3, 4));
    writer.shutdown().await?;
    database.pool().close().await;
    Ok(())
}

#[tokio::test]
async fn every_precommit_stage_rolls_back_all_writes() -> TestResult {
    for stage in [
        WriteStage::MarkerInserted,
        WriteStage::ResultInserted(user(1)),
        WriteStage::ResultInserted(user(2)),
        WriteStage::ResultInserted(user(3)),
        WriteStage::ResultInserted(user(4)),
        WriteStage::AggregateUpdated(user(1)),
        WriteStage::AggregateUpdated(user(2)),
        WriteStage::AggregateUpdated(user(3)),
        WriteStage::AggregateUpdated(user(4)),
        WriteStage::BeforeCommit,
    ] {
        let temporary = TemporaryDatabase::new()?;
        let database = Database::open(&temporary.path()).await?;
        seed(&database).await?;
        let writer = PersistenceCoordinator::with_hooks(database.clone(), Fault::at(stage));

        let result = writer.client().try_submit(mixed(1000)?)?.wait().await;

        assert!(
            matches!(result, Err(failure) if matches!(failure.cause, WriteError::InjectedFailure)),
            "{stage:?}"
        );
        writer.shutdown().await?;
        assert_eq!(totals(&database).await?, (0, 0, 0), "{stage:?}");
        database.pool().close().await;
    }
    Ok(())
}

#[tokio::test]
async fn identical_concurrent_submissions_apply_once() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    seed(&database).await?;
    let writer = PersistenceCoordinator::start(database.clone());
    let hand = mixed(1000)?;
    let mut submissions = Vec::new();

    for _ in 0..32 {
        submissions.push(writer.client().try_submit(Arc::clone(&hand))?);
    }
    let mut committed = 0;
    for submission in submissions {
        match submission.wait().await?.status() {
            CommitStatus::Committed => committed += 1,
            CommitStatus::AlreadyCommitted => {}
        }
    }

    assert_eq!(committed, 1);
    assert_eq!(totals(&database).await?, (1, 4, 4));
    writer.shutdown().await?;
    database.pool().close().await;
    Ok(())
}

#[tokio::test]
async fn changed_metadata_or_result_and_missing_aggregate_are_permanent_conflicts() -> TestResult {
    for mutation in [
        "UPDATE completed_hands SET room_id = '00000000-0000-0000-0000-000000000099'",
        "UPDATE completed_hands SET incarnation_id = '00000000-0000-0000-0000-000000000099'",
        "UPDATE completed_hands SET completed_at = completed_at + 1",
        "UPDATE hand_results SET unmatched_refund = 0",
        "DELETE FROM user_stats",
    ] {
        let temporary = TemporaryDatabase::new()?;
        let database = Database::open(&temporary.path()).await?;
        seed(&database).await?;
        let writer = PersistenceCoordinator::start(database.clone());
        let hand = mixed(1000)?;
        writer
            .client()
            .try_submit(Arc::clone(&hand))?
            .wait()
            .await?;
        sqlx::query(mutation).execute(database.pool()).await?;

        let result = writer.client().try_submit(hand)?.wait().await;

        assert!(
            matches!(result, Err(failure) if matches!(failure.cause, WriteError::Conflict) && failure.attempts == 1),
            "{mutation}"
        );
        writer.shutdown().await?;
        database.pool().close().await;
    }
    Ok(())
}

#[test]
fn mismatched_hash_is_refused_before_admission() -> TestResult {
    use openholdem_backend::engine::outcome::{PayloadHash, PendingOutcome};
    let original = mixed_outcome(1000)?;
    let forged = PendingOutcome::new(
        original.start().clone(),
        original.results().to_vec(),
        &|_| PayloadHash::from_bytes([0; 32]),
    )?;

    let result = FrozenHand::new(metadata()?, &forged);

    assert!(matches!(result, Err(WriteError::HashMismatch)));
    Ok(())
}
