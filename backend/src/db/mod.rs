//! Shared durable storage.
//!
//! Persistent counters and amounts use checked signed INTEGERs (`0..=i64::MAX`),
//! even though wire counters/revisions support all u64.
//! Task 13 must reject aggregate overflow within the completed-hand transaction.
//! Revisions are ephemeral; if persisted later they require the same range gate.

mod connection;
pub mod hands;
pub mod persistence;
pub mod stats;

pub use connection::{Database, DatabaseError, validate_sqlite_version};

use crate::engine::money::{ChipAmount, Counter, Revision};

/// A quantity cannot be represented by SQLite's signed INTEGER domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("quantity {value} exceeds the persistent signed INTEGER range")]
pub struct PersistenceRangeError {
    /// Original exact quantity, retained without truncation.
    pub value: u64,
}

/// Converts a historical counter to the explicitly bounded persistent range.
/// # Errors
/// Rejects counters above `i64::MAX` without wrapping or floating conversion.
pub fn counter_to_integer(counter: Counter) -> Result<i64, PersistenceRangeError> {
    i64::try_from(counter.value()).map_err(|_| PersistenceRangeError {
        value: counter.value(),
    })
}

/// Converts a revision if an adapter needs persistent revision metadata.
/// # Errors
/// Rejects revisions above `i64::MAX`; no room revisions are stored by this schema.
pub fn revision_to_integer(revision: Revision) -> Result<i64, PersistenceRangeError> {
    i64::try_from(revision.value()).map_err(|_| PersistenceRangeError {
        value: revision.value(),
    })
}

/// Converts checked chip units to SQLite INTEGER without a numeric cast.
/// # Errors
/// Rejects values outside the signed domain (already excluded by `ChipAmount`).
pub fn chips_to_integer(amount: ChipAmount) -> Result<i64, PersistenceRangeError> {
    i64::try_from(amount.value()).map_err(|_| PersistenceRangeError {
        value: amount.value(),
    })
}
