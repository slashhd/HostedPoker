//! Persistent identity and completed-result constraint coverage.

#[path = "support/database.rs"]
mod support;

use openholdem_backend::db::Database;
use support::TemporaryDatabase;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const USER: &str = "00000000-0000-0000-0000-000000000001";
const PLAYER: &str = "00000000-0000-0000-0000-000000000002";
const OTHER: &str = "00000000-0000-0000-0000-000000000009";
const HAND: &str = "00000000-0000-0000-0000-000000000003";
const PHC: &str = "$argon2id$v=19$m=19456,t=2,p=1$c2FsdA$aGFzaA";

async fn seed(database: &Database) -> TestResult {
    sqlx::query("INSERT INTO users VALUES (?, ?, 'alice', ?, 'Alice')")
        .bind(USER)
        .bind(PLAYER)
        .bind(PHC)
        .execute(database.pool())
        .await?;
    sqlx::query("INSERT INTO completed_hands VALUES (?, ?, ?, 123, zeroblob(32))")
        .bind(HAND)
        .bind(PLAYER)
        .bind(OTHER)
        .execute(database.pool())
        .await?;
    sqlx::query("INSERT INTO user_stats (user_id) VALUES (?)")
        .bind(USER)
        .execute(database.pool())
        .await?;
    Ok(())
}

#[tokio::test]
async fn identity_constraints_reject_invalid_and_duplicate_registered_users() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    seed(&database).await?;

    for (user, player, username, phc, display) in [
        (OTHER, OTHER, "alice", PHC, "Alice"),
        (OTHER, PLAYER, "bob", PHC, "Bob"),
        (USER, OTHER, "bob", PHC, "Bob"),
        (OTHER, OTHER, "Alice", PHC, "Alice"),
        (OTHER, OTHER, "a!b", PHC, "Alice"),
        (OTHER, OTHER, "ab", PHC, "Alice"),
        (OTHER, OTHER, "abcdefghijklmnopqrstuvwxy", PHC, "Alice"),
        (OTHER, OTHER, "bob", "plaintext-password", "Bob"),
        (OTHER, OTHER, "bob", PHC, ""),
        (
            OTHER,
            OTHER,
            "bob",
            PHC,
            "abcdefghijklmnopqrstuvwxyz1234567",
        ),
        (OTHER, OTHER, "bob", PHC, "Bob\0hidden"),
    ] {
        let result = sqlx::query("INSERT INTO users VALUES (?, ?, ?, ?, ?)")
            .bind(user)
            .bind(player)
            .bind(username)
            .bind(phc)
            .bind(display)
            .execute(database.pool())
            .await;

        assert!(
            matches!(result, Err(sqlx::Error::Database(_))),
            "{username}"
        );
    }
    database.pool().close().await;
    Ok(())
}

#[tokio::test]
async fn sessions_reject_raw_tokens_guests_and_invalid_expiry() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    seed(&database).await?;

    for statement in [
        "INSERT INTO sessions VALUES ('raw-token', ?, 100, 100, 43300, 604900)",
        "INSERT INTO sessions VALUES (zeroblob(31), ?, 100, 100, 43300, 604900)",
        "INSERT INTO sessions VALUES (zeroblob(32), ?, -1, 100, 43300, 604900)",
        "INSERT INTO sessions VALUES (zeroblob(32), ?, 100, 99, 43300, 604900)",
        "INSERT INTO sessions VALUES (zeroblob(32), ?, 100, 100, 100, 604900)",
        "INSERT INTO sessions VALUES (zeroblob(32), ?, 100, 100, 43301, 604900)",
        "INSERT INTO sessions VALUES (zeroblob(32), ?, 100, 100, 43300, 604901)",
        "INSERT INTO sessions VALUES (zeroblob(32), ?, 100, 100, 43300, 43299)",
    ] {
        let result = sqlx::query(statement)
            .bind(USER)
            .execute(database.pool())
            .await;

        assert!(
            matches!(result, Err(sqlx::Error::Database(_))),
            "{statement}"
        );
    }
    let guest =
        sqlx::query("INSERT INTO sessions VALUES (zeroblob(32), ?, 100, 100, 43300, 604900)")
            .bind(OTHER)
            .execute(database.pool())
            .await;
    assert!(matches!(guest, Err(sqlx::Error::Database(error)) if error.is_foreign_key_violation()));
    sqlx::query("INSERT INTO sessions VALUES (zeroblob(32), ?, 100, 100, 43300, 604900)")
        .bind(USER)
        .execute(database.pool())
        .await?;
    let duplicate = sqlx::query("INSERT INTO sessions SELECT * FROM sessions")
        .execute(database.pool())
        .await;
    assert!(matches!(duplicate, Err(sqlx::Error::Database(error)) if error.is_unique_violation()));
    database.pool().close().await;
    Ok(())
}

#[tokio::test]
async fn completion_constraints_reject_guests_partial_results_and_invalid_hashes() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    seed(&database).await?;

    for statement in [
        "INSERT INTO hand_results VALUES (?, ?, -1, 100, 101, 0, 0, 0, 0, 0)",
        "INSERT INTO hand_results VALUES (?, ?, 100, 100, 1, 0, 0, 0, 0, 0)",
        "INSERT INTO hand_results VALUES (?, ?, 100, 100, 0, 101, 0, 0, 0, 0)",
        "INSERT INTO hand_results VALUES (?, ?, 100, 100, 0, 10, 91, 1, 0, 0)",
        "INSERT INTO hand_results VALUES (?, ?, 100, 100, 0, 0, 1, 0, 0, 0)",
        "INSERT INTO hand_results VALUES (?, ?, 100, 100, 0, 0, 0, 0, 2, 0)",
        "INSERT INTO hand_results VALUES (?, ?, 100, 100, 0, 0, 1, 1, 0, 1)",
    ] {
        let result = sqlx::query(statement)
            .bind(HAND)
            .bind(USER)
            .execute(database.pool())
            .await;

        assert!(
            matches!(result, Err(sqlx::Error::Database(_))),
            "{statement}"
        );
    }
    for (hand, user) in [(HAND, OTHER), (OTHER, USER)] {
        let result =
            sqlx::query("INSERT INTO hand_results VALUES (?, ?, 100, 100, 0, 0, 0, 0, 0, 0)")
                .bind(hand)
                .bind(user)
                .execute(database.pool())
                .await;
        assert!(
            matches!(result, Err(sqlx::Error::Database(error)) if error.is_foreign_key_violation())
        );
    }
    let hash = sqlx::query("INSERT INTO completed_hands VALUES (?, ?, ?, 123, zeroblob(31))")
        .bind(OTHER)
        .bind(PLAYER)
        .bind(OTHER)
        .execute(database.pool())
        .await;
    assert!(matches!(hash, Err(sqlx::Error::Database(_))));
    let duplicate = sqlx::query("INSERT INTO completed_hands SELECT * FROM completed_hands")
        .execute(database.pool())
        .await;
    assert!(matches!(duplicate, Err(sqlx::Error::Database(error)) if error.is_unique_violation()));
    database.pool().close().await;
    Ok(())
}

#[tokio::test]
async fn aggregate_constraints_reject_guests_inconsistent_counts_and_numeric_overflow() -> TestResult
{
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    seed(&database).await?;

    for statement in [
        "UPDATE user_stats SET hands_played = -1 WHERE user_id = ?",
        "UPDATE user_stats SET hands_won = 1 WHERE user_id = ?",
        "UPDATE user_stats SET showdowns_played = 1 WHERE user_id = ?",
        "UPDATE user_stats SET showdowns_won = 1 WHERE user_id = ?",
        "UPDATE user_stats SET chips_won = -1 WHERE user_id = ?",
        "UPDATE user_stats SET chips_lost = -1 WHERE user_id = ?",
        "UPDATE user_stats SET hands_played = 9223372036854775807 + 1 WHERE user_id = ?",
        "UPDATE user_stats SET chips_won = 9223372036854775807 + 1 WHERE user_id = ?",
        "UPDATE user_stats SET chips_lost = '18446744073709551615' WHERE user_id = ?",
    ] {
        let result = sqlx::query(statement)
            .bind(USER)
            .execute(database.pool())
            .await;

        assert!(
            matches!(result, Err(sqlx::Error::Database(_))),
            "{statement}"
        );
    }
    let guest = sqlx::query("INSERT INTO user_stats (user_id) VALUES (?)")
        .bind(OTHER)
        .execute(database.pool())
        .await;
    assert!(matches!(guest, Err(sqlx::Error::Database(error)) if error.is_foreign_key_violation()));
    let duplicate = sqlx::query("INSERT INTO user_stats SELECT * FROM user_stats")
        .execute(database.pool())
        .await;
    assert!(matches!(duplicate, Err(sqlx::Error::Database(error)) if error.is_unique_violation()));
    database.pool().close().await;
    Ok(())
}
