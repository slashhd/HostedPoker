use std::{collections::BTreeMap, path::Path, time::Duration};

use sqlx::{
    ConnectOptions, SqlitePool,
    migrate::Migrator,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
};

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");
const SCHEMA: &str = concat!(
    include_str!("../../migrations/0001_identity_and_results.sql"),
    "\n",
    include_str!("../../migrations/0002_hand_result_extrema.sql"),
);

/// Initialization refused before a usable shared database is published.
#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    /// SQLite access failed.
    #[error("database access failed")]
    Sqlite(#[from] sqlx::Error),
    /// Embedded migrations or their checksums are incompatible.
    #[error("database migration failed")]
    Migration(#[from] sqlx::migrate::MigrateError),
    /// Linked SQLite predates the WAL-reset fix or its version is malformed.
    #[error("SQLite {version} is unsupported; require >= 3.51.3")]
    UnsupportedSqlite {
        /// Version returned by the linked SQLite library.
        version: String,
    },
    /// An applied schema definition has drifted or integrity checks failed.
    #[error("database schema validation failed for {object}")]
    InvalidSchema {
        /// Schema object or integrity gate that failed.
        object: String,
    },
    /// WAL was not accepted by the filesystem/VFS.
    #[error("database requires WAL journal mode")]
    WalUnavailable,
}

/// One bounded pool, constructed once at service startup and shared by adapters.
///
/// WAL requires local storage with working fsync; host hardware still controls
/// durability. Keep the database, WAL and SHM files together for backup/hosting.
#[derive(Debug, Clone)]
pub struct Database {
    pool: SqlitePool,
}

impl Database {
    /// Opens one persistent path with durable PRAGMAs and embedded migrations.
    /// Returns only after all initialization gates pass; callers must share this
    /// pool rather than opening independent databases or per-room pools.
    /// # Errors
    /// Refuses unsupported SQLite, migration/schema drift, integrity failures,
    /// unavailable WAL or database I/O failures.
    /// # Cancel Safety
    /// Cancellation never publishes a pool. `SQLx` rolls back unfinished migration
    /// transactions; an already committed migration is safe to reopen.
    pub async fn open(path: &Path) -> Result<Self, DatabaseError> {
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .foreign_keys(true)
            .journal_mode(SqliteJournalMode::Wal)
            .synchronous(SqliteSynchronous::Full)
            .busy_timeout(Duration::from_secs(5))
            .disable_statement_logging();
        let pool = SqlitePoolOptions::new()
            .max_connections(4)
            .acquire_timeout(Duration::from_secs(5))
            .connect_with(options)
            .await?;
        let initialized = async {
            let version: String = sqlx::query_scalar("SELECT sqlite_version()")
                .fetch_one(&pool)
                .await?;
            validate_sqlite_version(&version)?;
            let journal: String = sqlx::query_scalar("PRAGMA journal_mode")
                .fetch_one(&pool)
                .await?;
            if journal != "wal" {
                return Err(DatabaseError::WalUnavailable);
            }
            MIGRATOR.run(&pool).await?;
            validate_schema(&pool).await
        }
        .await;
        match initialized {
            Ok(()) => Ok(Self { pool }),
            Err(error) => {
                pool.close().await;
                Err(error)
            }
        }
    }

    /// Borrows the initialized pool shared by identity and completion adapters.
    #[must_use]
    pub const fn pool(&self) -> &SqlitePool {
        &self.pool
    }
}

/// Requires the official SQLite WAL-reset fix, without guessed backport support.
/// # Errors
/// Rejects malformed versions and releases earlier than 3.51.3.
pub fn validate_sqlite_version(version: &str) -> Result<(), DatabaseError> {
    let mut parts = version.split('.');
    let parsed = (
        parts.next().and_then(|part| part.parse::<u32>().ok()),
        parts.next().and_then(|part| part.parse::<u32>().ok()),
        parts.next().and_then(|part| part.parse::<u32>().ok()),
        parts.next(),
    );
    match parsed {
        (Some(major), Some(minor), Some(patch), None) if (major, minor, patch) >= (3, 51, 3) => {
            Ok(())
        }
        _ => Err(DatabaseError::UnsupportedSqlite {
            version: version.to_owned(),
        }),
    }
}

async fn validate_schema(pool: &SqlitePool) -> Result<(), DatabaseError> {
    let mut transaction = pool.begin().await?;
    let definitions: Vec<(String, String)> = sqlx::query_as(
        "SELECT name, sql FROM sqlite_schema WHERE sql IS NOT NULL AND name != '_sqlx_migrations' AND name NOT GLOB 'sqlite_*'",
    )
    .fetch_all(&mut *transaction)
    .await?;
    let mut stored: BTreeMap<_, _> = definitions.into_iter().collect();
    for definition in SCHEMA
        .split(';')
        .map(str::trim)
        .filter(|part| !part.is_empty())
    {
        let object =
            definition
                .split_whitespace()
                .nth(2)
                .ok_or_else(|| DatabaseError::InvalidSchema {
                    object: "embedded schema".to_owned(),
                })?;
        if stored
            .remove(object)
            .as_deref()
            .map(|sql| sql.replace("\r\n", "\n"))
            != Some(definition.replace("\r\n", "\n"))
        {
            return Err(DatabaseError::InvalidSchema {
                object: object.to_owned(),
            });
        }
    }
    if let Some(object) = stored.into_keys().next() {
        return Err(DatabaseError::InvalidSchema { object });
    }
    let integrity: String = sqlx::query_scalar("PRAGMA quick_check")
        .fetch_one(&mut *transaction)
        .await?;
    if integrity != "ok" {
        return Err(DatabaseError::InvalidSchema {
            object: "quick_check".to_owned(),
        });
    }
    if sqlx::query("PRAGMA foreign_key_check")
        .fetch_optional(&mut *transaction)
        .await?
        .is_some()
    {
        return Err(DatabaseError::InvalidSchema {
            object: "foreign_key_check".to_owned(),
        });
    }
    transaction.commit().await?;
    Ok(())
}
