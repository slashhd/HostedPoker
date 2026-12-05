use super::{
    database_support::TemporaryDatabase,
    support::{TestResult, metadata, mixed, player, seed, totals, user},
};
use openholdem_backend::{
    db::{
        Database,
        hands::{CompletedAt, FrozenHand},
        persistence::{CommitStatus, PersistenceCoordinator, WriteError},
        stats,
    },
    engine::{
        ids::HandId,
        money::ChipAmount,
        outcome::{PayloadHash, PendingOutcome, Settlement},
        participants::{HandStart, Participant},
    },
};
use std::sync::Arc;
use uuid::Uuid;

#[tokio::test]
async fn guest_only_completion_stores_only_an_anonymous_marker() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    let start = HandStart::new(
        HandId::from_uuid(Uuid::from_u128(1000)),
        vec![
            Participant::new(player(5), None, ChipAmount::new(10)?),
            Participant::new(player(6), None, ChipAmount::new(10)?),
        ],
    )?;
    let outcome = PendingOutcome::new(
        start,
        vec![
            Settlement::new(player(5), ChipAmount::new(20)?, ChipAmount::new(20)?),
            Settlement::new(player(6), ChipAmount::ZERO, ChipAmount::ZERO),
        ],
        &PayloadHash::sha256,
    )?;
    let hand = Arc::new(FrozenHand::new(metadata()?, &outcome)?);
    let writer = PersistenceCoordinator::start(database.clone());

    let receipt = writer
        .client()
        .try_submit(Arc::clone(&hand))?
        .wait()
        .await?;
    let retry = writer.client().try_submit(hand)?.wait().await?;

    assert_eq!(receipt.status(), CommitStatus::Committed);
    assert_eq!(retry.status(), CommitStatus::AlreadyCommitted);
    assert_eq!(totals(&database).await?, (1, 0, 0));
    let identities: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(database.pool())
        .await?;
    assert_eq!(identities, 0);
    writer.shutdown().await?;
    database.pool().close().await;
    Ok(())
}

#[tokio::test]
async fn aggregate_limits_rollback_earlier_participants_without_float_promotion() -> TestResult {
    for initial in [
        "INSERT INTO user_stats (user_id, hands_played) VALUES (?, 9223372036854775807)",
        "INSERT INTO user_stats (user_id, chips_won) VALUES (?, 9223372036854775807)",
        "INSERT INTO user_stats (user_id, chips_lost) VALUES (?, 9223372036854775807)",
    ] {
        let temporary = TemporaryDatabase::new()?;
        let database = Database::open(&temporary.path()).await?;
        seed(&database).await?;
        let number = if initial.contains("chips_lost") { 4 } else { 2 };
        sqlx::query(initial)
            .bind(user(number).to_string())
            .execute(database.pool())
            .await?;
        let before = stats::read(&database, user(number)).await?;
        let writer = PersistenceCoordinator::start(database.clone());

        let result = writer.client().try_submit(mixed(1000)?)?.wait().await;

        assert!(
            matches!(result, Err(failure) if matches!(failure.cause, WriteError::AggregateOverflow) && failure.attempts == 1)
        );
        assert_eq!(stats::read(&database, user(number)).await?, before);
        assert!(stats::read(&database, user(1)).await?.is_none());
        let rows: (i64, i64, String) = sqlx::query_as("SELECT (SELECT count(*) FROM completed_hands), (SELECT count(*) FROM hand_results), typeof(chips_won) FROM user_stats").fetch_one(database.pool()).await?;
        assert_eq!(rows, (0, 0, "integer".to_owned()));
        writer.shutdown().await?;
        database.pool().close().await;
    }
    Ok(())
}

#[tokio::test]
async fn maximum_and_above_javascript_integer_amounts_survive_reopen() -> TestResult {
    for amount in [9_007_199_254_740_993, ChipAmount::MAX.value()] {
        let temporary = TemporaryDatabase::new()?;
        let database = Database::open(&temporary.path()).await?;
        seed(&database).await?;
        let amount = ChipAmount::new(amount)?;
        let start = HandStart::new(
            HandId::from_uuid(Uuid::from_u128(1000)),
            vec![
                Participant::new(player(1), Some(user(1)), ChipAmount::ZERO),
                Participant::new(player(2), Some(user(2)), amount),
            ],
        )?;
        let outcome = PendingOutcome::new(
            start,
            vec![
                Settlement::new(player(1), amount, amount).at_showdown(),
                Settlement::new(player(2), ChipAmount::ZERO, ChipAmount::ZERO).at_showdown(),
            ],
            &PayloadHash::sha256,
        )?;
        let writer = PersistenceCoordinator::start(database.clone());

        writer
            .client()
            .try_submit(Arc::new(FrozenHand::new(metadata()?, &outcome)?))?
            .wait()
            .await?;

        writer.shutdown().await?;
        database.pool().close().await;
        let reopened = Database::open(&temporary.path()).await?;
        let winner = stats::read(&reopened, user(1))
            .await?
            .ok_or("missing winner")?;
        let loser = stats::read(&reopened, user(2))
            .await?
            .ok_or("missing loser")?;
        assert_eq!(winner.chips_won, amount);
        assert_eq!(loser.chips_lost, amount);
        assert_eq!(winner.biggest_win, amount);
        assert_eq!(winner.biggest_loss, ChipAmount::ZERO);
        assert_eq!(loser.biggest_win, ChipAmount::ZERO);
        assert_eq!(loser.biggest_loss, amount);
        assert_eq!(loser.showdowns_played.value(), 1);
        assert_eq!(loser.showdowns_won.value(), 0);
        reopened.pool().close().await;
    }
    Ok(())
}

#[tokio::test]
async fn foreign_key_failure_cannot_leave_earlier_results_or_marker() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    seed(&database).await?;
    sqlx::query("DELETE FROM users WHERE user_id = ?")
        .bind(user(4).to_string())
        .execute(database.pool())
        .await?;
    let writer = PersistenceCoordinator::start(database.clone());

    let result = writer.client().try_submit(mixed(1000)?)?.wait().await;

    assert!(
        matches!(result, Err(failure) if matches!(&failure.cause, WriteError::Database(sqlx::Error::Database(error)) if error.is_foreign_key_violation()) && failure.attempts == 1)
    );
    assert_eq!(totals(&database).await?, (0, 0, 0));
    writer.shutdown().await?;
    database.pool().close().await;
    Ok(())
}

#[test]
fn completion_timestamp_rejects_negative_and_preserves_maximum() -> TestResult {
    assert!(matches!(
        CompletedAt::new(-1),
        Err(WriteError::InvalidTimestamp)
    ));
    assert_eq!(CompletedAt::new(i64::MAX)?.seconds(), i64::MAX);
    Ok(())
}
