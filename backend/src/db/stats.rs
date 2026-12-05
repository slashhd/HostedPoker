//! Checked lifetime aggregates; all updates run inside the hand transaction.

use super::{Database, hands::RegisteredResult, persistence::WriteError};
use crate::engine::{
    ids::UserId,
    money::{ChipAmount, Counter},
};
use sqlx::SqliteConnection;

/// Exact historical aggregates. Ratios are derived by the consumer, not stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserStats {
    /// Every dealt committed hand, including folds and zero-net hands.
    pub hands_played: Counter,
    /// Hands with a positive pot share, excluding unmatched refunds.
    pub hands_won: Counter,
    /// Non-folded participation in a contested showdown.
    pub showdowns_played: Counter,
    /// Positive pot shares at contested showdowns.
    pub showdowns_won: Counter,
    /// Sum of positive per-hand net stack changes.
    pub chips_won: ChipAmount,
    /// Sum of negative per-hand net stack change magnitudes.
    pub chips_lost: ChipAmount,
    /// Largest positive committed per-hand net stack change, or zero.
    pub biggest_win: ChipAmount,
    /// Largest negative committed per-hand net stack change magnitude, or zero.
    pub biggest_loss: ChipAmount,
}

#[derive(Debug, Default, sqlx::FromRow)]
struct StoredStats {
    hands_played: i64,
    hands_won: i64,
    showdowns_played: i64,
    showdowns_won: i64,
    chips_won: i64,
    chips_lost: i64,
}

#[derive(Debug, sqlx::FromRow)]
struct HistoricalStats {
    #[sqlx(flatten)]
    totals: StoredStats,
    biggest_win: i64,
    biggest_loss: i64,
}

/// Reads registered statistics from the same shared pool used by the writer.
/// # Errors
/// Returns database or corrupt aggregate errors; an absent stats row returns `None`.
pub async fn read(database: &Database, user: UserId) -> Result<Option<UserStats>, WriteError> {
    let row: Option<HistoricalStats> = sqlx::query_as(
        "SELECT hands_played, hands_won, showdowns_played, showdowns_won, chips_won, chips_lost,
            max(coalesce((SELECT max(net_delta) FROM hand_results WHERE user_id = user_stats.user_id), 0), 0) AS biggest_win,
            -min(coalesce((SELECT min(net_delta) FROM hand_results WHERE user_id = user_stats.user_id), 0), 0) AS biggest_loss
         FROM user_stats WHERE user_id = ?")
        .bind(user.to_string()).fetch_optional(database.pool()).await?;
    row.map(|history| {
        let row = history.totals;
        Ok(UserStats {
            hands_played: Counter::new(
                u64::try_from(row.hands_played).map_err(|_| WriteError::CorruptRecord)?,
            ),
            hands_won: Counter::new(
                u64::try_from(row.hands_won).map_err(|_| WriteError::CorruptRecord)?,
            ),
            showdowns_played: Counter::new(
                u64::try_from(row.showdowns_played).map_err(|_| WriteError::CorruptRecord)?,
            ),
            showdowns_won: Counter::new(
                u64::try_from(row.showdowns_won).map_err(|_| WriteError::CorruptRecord)?,
            ),
            chips_won: ChipAmount::new(
                u64::try_from(row.chips_won).map_err(|_| WriteError::CorruptRecord)?,
            )?,
            chips_lost: ChipAmount::new(
                u64::try_from(row.chips_lost).map_err(|_| WriteError::CorruptRecord)?,
            )?,
            biggest_win: ChipAmount::new(
                u64::try_from(history.biggest_win).map_err(|_| WriteError::CorruptRecord)?,
            )?,
            biggest_loss: ChipAmount::new(
                u64::try_from(history.biggest_loss).map_err(|_| WriteError::CorruptRecord)?,
            )?,
        })
    })
    .transpose()
}

pub(crate) async fn apply(
    connection: &mut SqliteConnection,
    result: &RegisteredResult,
) -> Result<(), WriteError> {
    let current: StoredStats = sqlx::query_as("SELECT hands_played, hands_won, showdowns_played, showdowns_won, chips_won, chips_lost FROM user_stats WHERE user_id = ?")
        .bind(&result.user_id).fetch_optional(&mut *connection).await?.unwrap_or_default();
    let mut values = [
        current.hands_played,
        current.hands_won,
        current.showdowns_played,
        current.showdowns_won,
        current.chips_won,
        current.chips_lost,
    ];
    let gains = result.net_delta.max(0);
    let losses = result
        .net_delta
        .min(0)
        .checked_neg()
        .ok_or(WriteError::AggregateOverflow)?;
    for (value, delta) in values.iter_mut().zip([
        1,
        i64::from(result.won),
        i64::from(result.showdown_played),
        i64::from(result.showdown_won),
        gains,
        losses,
    ]) {
        *value = value
            .checked_add(delta)
            .ok_or(WriteError::AggregateOverflow)?;
    }
    let [played, won, showdowns, showdown_wins, chips_won, chips_lost] = values;
    sqlx::query("INSERT INTO user_stats (user_id, hands_played, hands_won, showdowns_played, showdowns_won, chips_won, chips_lost) VALUES (?, ?, ?, ?, ?, ?, ?) ON CONFLICT(user_id) DO UPDATE SET hands_played=excluded.hands_played, hands_won=excluded.hands_won, showdowns_played=excluded.showdowns_played, showdowns_won=excluded.showdowns_won, chips_won=excluded.chips_won, chips_lost=excluded.chips_lost")
        .bind(&result.user_id).bind(played).bind(won).bind(showdowns).bind(showdown_wins).bind(chips_won).bind(chips_lost)
        .execute(connection).await?;
    Ok(())
}
