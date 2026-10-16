//! Durable completion errors, receipts, and fault-injection boundary.

use super::{PersistenceRangeError, hands::CompletionMetadata};
use crate::engine::{ids::UserId, money::MoneyError, outcome::OutcomeIdentity};
use std::future::Future;

mod transaction;
mod writer;
pub use writer::{
    PersistenceClient, PersistenceCoordinator, PersistenceFailure, Submission, SubmitError,
};

/// A failed write attempt. Displays are sanitized; sources are for server diagnostics.
#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    /// Database access failed; only busy/locked and transport ambiguity are retryable.
    #[error("completed-hand database access failed")]
    Database(#[from] sqlx::Error),
    /// Accounting digest differs from the configured canonical SHA-256.
    #[error("completed-hand hash mismatch")]
    HashMismatch,
    /// An existing marker or result differs from the frozen input.
    #[error("completed-hand identity conflict or incomplete records")]
    Conflict,
    /// Persisted data cannot be represented by its domain type.
    #[error("invalid persistent accounting record")]
    CorruptRecord,
    /// Checked signed integer addition failed before any aggregate update.
    #[error("persistent aggregate limit reached")]
    AggregateOverflow,
    /// Completion time predates the Unix epoch.
    #[error("invalid completion timestamp")]
    InvalidTimestamp,
    /// Persistent range conversion failed.
    #[error("persistent quantity out of range")]
    Range(#[from] PersistenceRangeError),
    /// Engine accounting conversion failed.
    #[error("invalid completion accounting")]
    Money(#[from] MoneyError),
    /// Commit may have succeeded; reconcile the exact input before reporting success.
    #[error("completion acknowledgement unavailable")]
    AmbiguousAcknowledgement,
    /// A constructor-injected adapter deliberately failed at a transaction boundary.
    #[error("completion adapter refused the operation")]
    InjectedFailure,
    /// The supervisor exited before delivering a receipt; never assume rollback.
    #[error("completion worker unavailable")]
    WorkerUnavailable,
}

impl WriteError {
    pub(crate) fn retryable(&self) -> bool {
        match self {
            Self::Database(sqlx::Error::Database(error)) => error
                .code()
                .and_then(|code| code.parse::<i32>().ok())
                .is_some_and(|code| matches!(code & 255, 5 | 6)),
            Self::AmbiguousAcknowledgement
            | Self::Database(
                sqlx::Error::Io(_) | sqlx::Error::WorkerCrashed | sqlx::Error::PoolTimedOut,
            ) => true,
            Self::Database(_)
            | Self::HashMismatch
            | Self::Conflict
            | Self::CorruptRecord
            | Self::AggregateOverflow
            | Self::InvalidTimestamp
            | Self::Range(_)
            | Self::Money(_)
            | Self::InjectedFailure
            | Self::WorkerUnavailable => false,
        }
    }
}

/// Whether this attempt inserted or reconciled an existing exact completion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitStatus {
    /// This transaction inserted the hand, results and aggregates.
    Committed,
    /// Existing marker, metadata and all registered results match exactly.
    AlreadyCommitted,
}

/// Durable approval bound to the exact engine outcome and room lifetime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommitReceipt {
    pub(crate) identity: OutcomeIdentity,
    pub(crate) metadata: CompletionMetadata,
    pub(crate) status: CommitStatus,
}

impl CommitReceipt {
    /// Exact engine approval identity; receipt construction is private to storage.
    #[must_use]
    pub const fn identity(self) -> OutcomeIdentity {
        self.identity
    }
    /// Original room lifetime and completion timestamp.
    #[must_use]
    pub const fn metadata(self) -> CompletionMetadata {
        self.metadata
    }
    /// Whether this attempt inserted or reconciled.
    #[must_use]
    pub const fn status(self) -> CommitStatus {
        self.status
    }
}

/// Real transaction boundaries available to constructor-injected fault adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteStage {
    /// Marker was newly inserted inside the transaction.
    MarkerInserted,
    /// One registered result was inserted.
    ResultInserted(UserId),
    /// One aggregate was updated.
    AggregateUpdated(UserId),
    /// All writes are prepared, but not committed.
    BeforeCommit,
    /// SQLite committed, before acknowledgement reaches the coordinator.
    AfterCommit,
}

/// Trusted composition-only injection, never client-controlled configuration.
pub trait CompletionHooks: Send + Sync + 'static {
    /// Observes a real transaction boundary and may fail or delay its acknowledgement.
    fn reach(&self, stage: WriteStage) -> impl Future<Output = Result<(), WriteError>> + Send;
    /// Production retry clock; tests may record delays or synchronize external faults.
    fn wait_before_retry(&self, delay: std::time::Duration) -> impl Future<Output = ()> + Send {
        tokio::time::sleep(delay)
    }
}

/// Production adapter: no injected failures or acknowledgement delays.
#[derive(Debug)]
pub struct ReliableCompletion;
impl CompletionHooks for ReliableCompletion {
    fn reach(&self, _stage: WriteStage) -> impl Future<Output = Result<(), WriteError>> + Send {
        std::future::ready(Ok(()))
    }
}
