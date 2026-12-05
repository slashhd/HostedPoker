//! Real on-disk migration and initialization contract tests.

#[path = "support/database.rs"]
mod support;

use openholdem_backend::{
    db::{
        Database, DatabaseError, chips_to_integer, counter_to_integer, revision_to_integer,
        validate_sqlite_version,
    },
    engine::money::{ChipAmount, Counter, Revision},
};
use sqlx::{Connection, sqlite::SqliteConnectOptions};
use support::TemporaryDatabase;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[tokio::test]
async fn migrations_and_durable_pragmas_are_idempotent() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let path = temporary.path();
    let database = Database::open(&path).await?;
    sqlx::query("INSERT INTO users VALUES (?, ?, 'alice', '$argon2id$v=19$m=19456,t=2,p=1$c2FsdA$aGFzaA', 'Alice')")
        .bind("00000000-0000-0000-0000-000000000001")
        .bind("00000000-0000-0000-0000-000000000002")
        .execute(database.pool()).await?;
    database.pool().close().await;

    let reopened = Database::open(&path).await?;

    assert_eq!(reopened.pool().options().get_max_connections(), 4);
    let mut connections = Vec::new();
    for _ in 0..4 {
        let mut connection = reopened.pool().acquire().await?;
        assert_eq!(
            sqlx::query_scalar::<_, String>("PRAGMA journal_mode")
                .fetch_one(&mut *connection)
                .await?,
            "wal"
        );
        for (pragma, expected) in [
            ("PRAGMA synchronous", 2),
            ("PRAGMA foreign_keys", 1),
            ("PRAGMA busy_timeout", 5000),
        ] {
            assert_eq!(
                sqlx::query_scalar::<_, i64>(pragma)
                    .fetch_one(&mut *connection)
                    .await?,
                expected
            );
        }
        let paths: Vec<(i64, String, String)> = sqlx::query_as("PRAGMA database_list")
            .fetch_all(&mut *connection)
            .await?;
        assert_eq!(
            paths.iter().filter(|(_, name, _)| name == "main").count(),
            1
        );
        for (_, name, filename) in paths {
            match name.as_str() {
                "main" => assert_eq!(
                    std::fs::canonicalize(filename)?,
                    std::fs::canonicalize(&path)?
                ),
                "temp" => assert_eq!(filename, ""),
                _ => return Err(format!("unexpected attached database: {name}").into()),
            }
        }
        connections.push(connection);
    }
    drop(connections);
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM users")
            .fetch_one(reopened.pool())
            .await?,
        1
    );
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT version FROM _sqlx_migrations WHERE success = 1 ORDER BY version"
        )
        .fetch_all(reopened.pool())
        .await?,
        [1, 2]
    );
    let linked: String = sqlx::query_scalar("SELECT sqlite_version()")
        .fetch_one(reopened.pool())
        .await?;
    validate_sqlite_version(&linked)?;
    println!(
        "linked SQLite {linked}; 4 connections: WAL/FULL/FK/5000ms; one persistent database; each migration applied once"
    );
    reopened.pool().close().await;
    Ok(())
}

#[tokio::test]
async fn invalid_schema_and_duplicate_result_are_rejected() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    sqlx::raw_sql("INSERT INTO users VALUES ('00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000002', 'alice', '$argon2id$v=19$m=19456,t=2,p=1$c2FsdA$aGFzaA', 'Alice'); INSERT INTO completed_hands VALUES ('00000000-0000-0000-0000-000000000003', '00000000-0000-0000-0000-000000000004', '00000000-0000-0000-0000-000000000005', 123, zeroblob(32)); INSERT INTO hand_results VALUES ('00000000-0000-0000-0000-000000000003', '00000000-0000-0000-0000-000000000001', 100, 100, 0, 0, 0, 0, 0, 0);")
        .execute(database.pool()).await?;

    let duplicate = sqlx::query("INSERT INTO hand_results SELECT * FROM hand_results")
        .execute(database.pool())
        .await;

    assert!(matches!(duplicate, Err(sqlx::Error::Database(error)) if error.is_unique_violation()));
    sqlx::query("DROP TABLE sessions")
        .execute(database.pool())
        .await?;
    database.pool().close().await;
    assert!(matches!(
        Database::open(&temporary.path()).await,
        Err(DatabaseError::InvalidSchema { .. })
    ));
    println!("duplicate registered result rejected; schema drift refuses initialized pool");
    Ok(())
}

#[tokio::test]
async fn incompatible_existing_schema_prevents_initialization() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let mut connection = sqlx::SqliteConnection::connect_with(
        &SqliteConnectOptions::new()
            .filename(temporary.path())
            .create_if_missing(true),
    )
    .await?;
    sqlx::query("CREATE TABLE users (wrong INTEGER)")
        .execute(&mut connection)
        .await?;
    connection.close().await?;

    let result = Database::open(&temporary.path()).await;

    assert!(matches!(result, Err(DatabaseError::Migration(_))));
    Ok(())
}

#[tokio::test]
async fn changed_migration_checksum_prevents_initialization() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    sqlx::query("UPDATE _sqlx_migrations SET checksum = zeroblob(48)")
        .execute(database.pool())
        .await?;
    database.pool().close().await;

    let result = Database::open(&temporary.path()).await;

    assert!(matches!(result, Err(DatabaseError::Migration(_))));
    Ok(())
}

#[test]
fn unsafe_sqlite_versions_are_rejected() {
    for version in ["3.51.2", "3.50.6", "3.9.0", "3.51", "3.51.3.1", "invalid"] {
        assert!(validate_sqlite_version(version).is_err(), "{version}");
    }
    for version in ["3.51.3", "3.52.0", "4.0.0"] {
        assert!(validate_sqlite_version(version).is_ok(), "{version}");
    }
}

#[tokio::test]
async fn persistent_integer_boundaries_survive_reopening() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    let maximum = u64::try_from(i64::MAX)?;
    sqlx::query("INSERT INTO users VALUES (?, ?, 'alice', '$argon2id$v=19$m=19456,t=2,p=1$c2FsdA$aGFzaA', 'Alice')")
        .bind("00000000-0000-0000-0000-000000000001")
        .bind("00000000-0000-0000-0000-000000000002")
        .execute(database.pool()).await?;
    sqlx::query(
        "INSERT INTO user_stats (user_id, hands_played, chips_won, chips_lost) VALUES (?, ?, ?, ?)",
    )
    .bind("00000000-0000-0000-0000-000000000001")
    .bind(counter_to_integer(Counter::new(maximum))?)
    .bind(chips_to_integer(ChipAmount::new(maximum)?)?)
    .bind(counter_to_integer(Counter::new(9_007_199_254_740_993))?)
    .execute(database.pool())
    .await?;
    database.pool().close().await;

    let reopened = Database::open(&temporary.path()).await?;
    let stored: (i64, i64, i64) =
        sqlx::query_as("SELECT hands_played, chips_won, chips_lost FROM user_stats")
            .fetch_one(reopened.pool())
            .await?;

    assert_eq!(stored, (i64::MAX, i64::MAX, 9_007_199_254_740_993));
    reopened.pool().close().await;
    Ok(())
}

#[test]
fn persistence_conversions_preserve_integer_boundaries_without_truncation() -> TestResult {
    let maximum = u64::try_from(i64::MAX)?;

    for value in [0, 9_007_199_254_740_993, maximum] {
        assert_eq!(
            counter_to_integer(Counter::new(value))?,
            i64::try_from(value)?
        );
        assert_eq!(
            revision_to_integer(Revision::new(value))?,
            i64::try_from(value)?
        );
        assert_eq!(
            chips_to_integer(ChipAmount::new(value)?)?,
            i64::try_from(value)?
        );
    }
    for value in [maximum.checked_add(1).ok_or("fixture overflow")?, u64::MAX] {
        assert_eq!(
            counter_to_integer(Counter::new(value)).map_err(|error| error.value),
            Err(value)
        );
        assert_eq!(
            revision_to_integer(Revision::new(value)).map_err(|error| error.value),
            Err(value)
        );
    }
    Ok(())
}
