//! Fail-closed initialization against altered on-disk databases.

#[path = "support/database.rs"]
mod support;

use openholdem_backend::db::{Database, DatabaseError};
use sqlx::{Connection, sqlite::SqliteConnectOptions};
use support::TemporaryDatabase;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[tokio::test]
async fn initialization_rejects_unexpected_result_triggers() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    sqlx::query("CREATE TRIGGER discard_result BEFORE INSERT ON hand_results BEGIN SELECT RAISE(IGNORE); END")
        .execute(database.pool()).await?;
    database.pool().close().await;

    let result = Database::open(&temporary.path()).await;

    match result {
        Err(DatabaseError::InvalidSchema { object }) => assert_eq!(object, "discard_result"),
        Ok(database) => {
            database.pool().close().await;
            return Err("initialization accepted a trigger that silently discards results".into());
        }
        Err(error) => return Err(error.into()),
    }
    Ok(())
}

#[tokio::test]
async fn initialization_rejects_existing_foreign_key_violations() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    database.pool().close().await;
    let mut connection = sqlx::SqliteConnection::connect_with(
        &SqliteConnectOptions::new()
            .filename(temporary.path())
            .foreign_keys(false),
    )
    .await?;
    sqlx::query("INSERT INTO user_stats (user_id) VALUES ('00000000-0000-0000-0000-000000000001')")
        .execute(&mut connection)
        .await?;
    connection.close().await?;

    let result = Database::open(&temporary.path()).await;

    assert!(
        matches!(result, Err(DatabaseError::InvalidSchema { object }) if object == "foreign_key_check")
    );
    Ok(())
}

#[tokio::test]
async fn initialization_rejects_existing_check_violations() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    database.pool().close().await;
    let mut connection = sqlx::SqliteConnection::connect_with(
        &SqliteConnectOptions::new()
            .filename(temporary.path())
            .pragma("ignore_check_constraints", "ON"),
    )
    .await?;
    sqlx::query("INSERT INTO completed_hands VALUES ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000003', -1, zeroblob(32))")
        .execute(&mut connection).await?;
    connection.close().await?;

    let result = Database::open(&temporary.path()).await;

    assert!(
        matches!(result, Err(DatabaseError::InvalidSchema { object }) if object == "quick_check")
    );
    Ok(())
}

#[tokio::test]
async fn initialization_rejects_missing_required_index() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    sqlx::query("DROP INDEX sessions_user_id")
        .execute(database.pool())
        .await?;
    database.pool().close().await;

    let result = Database::open(&temporary.path()).await;

    assert!(
        matches!(result, Err(DatabaseError::InvalidSchema { object }) if object == "sessions_user_id")
    );
    Ok(())
}
