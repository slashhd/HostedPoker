use super::{AuthError, Principal, tokens::TokenHash};
use crate::engine::ids::{PlayerId, UserId};
use sqlx::SqlitePool;

pub(super) struct StoredSession {
    pub principal: Principal,
    pub absolute: i64,
}

#[derive(sqlx::FromRow)]
struct SessionRow {
    user_id: String,
    player_id: String,
    display_name: String,
    absolute_expires_at: i64,
}

pub(super) async fn load(
    pool: &SqlitePool,
    hash: TokenHash,
    now: i64,
) -> Result<Option<StoredSession>, AuthError> {
    let row: Option<SessionRow> = sqlx::query_as("SELECT users.user_id, users.player_id, users.display_name, sessions.absolute_expires_at FROM sessions JOIN users USING(user_id) WHERE token_hash = ? AND idle_expires_at > ? AND absolute_expires_at > ? AND created_at <= ?")
        .bind(hash.0.as_slice()).bind(now).bind(now).bind(now).fetch_optional(pool).await.map_err(|_| AuthError::Unavailable)?;
    row.map(|row| {
        Ok(StoredSession {
            principal: Principal::Registered {
                user_id: row.user_id.parse().map_err(|_| AuthError::Unavailable)?,
                player_id: row.player_id.parse().map_err(|_| AuthError::Unavailable)?,
                display_name: row.display_name,
            },
            absolute: row.absolute_expires_at,
        })
    })
    .transpose()
}

pub(super) async fn touch(
    pool: &SqlitePool,
    hash: TokenHash,
    times: (i64, i64),
) -> Result<(), AuthError> {
    let updated = sqlx::query(
        "UPDATE sessions SET last_seen_at = ?, idle_expires_at = ? WHERE token_hash = ?",
    )
    .bind(times.0)
    .bind(times.1)
    .bind(hash.0.as_slice())
    .execute(pool)
    .await
    .map_err(|error| match error {
        sqlx::Error::Database(error) => metadata_database_error(error.code().as_deref()),
        sqlx::Error::Io(_) | sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed => {
            AuthError::MaintenanceUnavailable
        }
        _ => AuthError::Unavailable,
    })?;
    if updated.rows_affected() != 1 {
        return Err(AuthError::Unavailable);
    }
    Ok(())
}

fn metadata_database_error(code: Option<&str>) -> AuthError {
    let primary = code
        .and_then(|code| code.parse::<u32>().ok())
        .map(|code| code & 255);
    match primary {
        Some(3 | 5 | 6 | 8 | 9 | 10 | 13 | 14 | 15) => AuthError::MaintenanceUnavailable,
        _ => AuthError::Unavailable,
    }
}

#[derive(sqlx::FromRow)]
pub(super) struct AccountRow {
    pub user_id: String,
    pub player_id: String,
    pub display_name: String,
    pub password_phc: String,
}

pub(super) async fn account(
    pool: &SqlitePool,
    username: &str,
) -> Result<Option<AccountRow>, AuthError> {
    sqlx::query_as(
        "SELECT user_id, player_id, display_name, password_phc FROM users WHERE username = ?",
    )
    .bind(username)
    .fetch_optional(pool)
    .await
    .map_err(|_| AuthError::Unavailable)
}

pub(super) struct NewAccount {
    pub user_id: UserId,
    pub player_id: PlayerId,
    pub username: String,
    pub display_name: String,
    pub phc: String,
}

pub(super) struct Rotation {
    pub old: TokenHash,
    pub candidate: TokenHash,
    pub principal: Option<Principal>,
    pub account: Option<NewAccount>,
}

pub(super) async fn rotate(
    pool: &SqlitePool,
    change: &Rotation,
    now: i64,
) -> Result<(), AuthError> {
    let mut transaction = pool.begin().await.map_err(|_| AuthError::Unavailable)?;
    if let Some(account) = &change.account {
        let inserted = sqlx::query("INSERT INTO users(user_id, player_id, username, display_name, password_phc) VALUES(?, ?, ?, ?, ?) ON CONFLICT(username) DO NOTHING")
            .bind(account.user_id.to_string()).bind(account.player_id.to_string()).bind(&account.username).bind(&account.display_name).bind(&account.phc)
            .execute(&mut *transaction).await.map_err(|_| AuthError::Unavailable)?;
        if inserted.rows_affected() == 0 {
            transaction
                .rollback()
                .await
                .map_err(|_| AuthError::Unavailable)?;
            return Err(AuthError::Credentials);
        }
        sqlx::query("INSERT INTO user_stats(user_id) VALUES(?)")
            .bind(account.user_id.to_string())
            .execute(&mut *transaction)
            .await
            .map_err(|_| AuthError::Unavailable)?;
    }
    sqlx::query("DELETE FROM sessions WHERE token_hash = ? OR idle_expires_at <= ? OR absolute_expires_at <= ?")
        .bind(change.old.0.as_slice()).bind(now).bind(now).execute(&mut *transaction).await.map_err(|_| AuthError::Unavailable)?;
    if let Some(Principal::Registered { user_id, .. }) = &change.principal {
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM sessions")
            .fetch_one(&mut *transaction)
            .await
            .map_err(|_| AuthError::Unavailable)?;
        if count >= 4096 {
            transaction
                .rollback()
                .await
                .map_err(|_| AuthError::Unavailable)?;
            return Err(AuthError::Limited);
        }
        sqlx::query("INSERT INTO sessions(token_hash, user_id, created_at, last_seen_at, idle_expires_at, absolute_expires_at) VALUES(?, ?, ?, ?, ?, ?)")
            .bind(change.candidate.0.as_slice()).bind(user_id.to_string()).bind(now).bind(now).bind(now + 43_200).bind(now + 604_800)
            .execute(&mut *transaction).await.map_err(|_| AuthError::Unavailable)?;
    }
    match transaction.commit().await {
        Ok(()) => Ok(()),
        Err(_) => reconcile(pool, change, now).await,
    }
}

async fn reconcile(pool: &SqlitePool, change: &Rotation, now: i64) -> Result<(), AuthError> {
    let expected = match &change.principal {
        Some(Principal::Registered { user_id, .. }) => user_id.to_string(),
        Some(Principal::Guest { .. }) | None => return Err(AuthError::Unavailable),
    };
    let stored: Option<(String, i64, i64)> = sqlx::query_as(
        "SELECT user_id, created_at, absolute_expires_at FROM sessions WHERE token_hash = ?",
    )
    .bind(change.candidate.0.as_slice())
    .fetch_optional(pool)
    .await
    .map_err(|_| AuthError::Unavailable)?;
    if stored == Some((expected, now, now + 604_800)) {
        Ok(())
    } else {
        Err(AuthError::Unavailable)
    }
}

#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;
