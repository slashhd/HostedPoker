//! Process-wide bounded scheduling for the pure synchronous chip solvers.

use crate::engine::{
    chips::{
        ChangeTable, ChipError, CirculatingCap, CustomSolverLease, Denominations, SolverCache,
        SolverPoolError,
    },
    types::MAX_ROOM_CIRCULATING_VALUE,
};
use std::sync::{Mutex, OnceLock};
use thiserror::Error;
use tokio::sync::Semaphore;

static WORKER: Semaphore = Semaphore::const_new(1);
static CACHE: OnceLock<Mutex<SolverCache>> = OnceLock::new();

/// Scheduling failures remain outside the synchronous engine error contract.
#[derive(Debug, Error)]
pub enum ChipServiceError {
    /// One job is already running or queued; admission is fail-fast and bounded.
    #[error("chip worker is busy")]
    Busy,
    /// A previous worker panicked while holding the cache.
    #[error("chip cache is poisoned")]
    Poisoned,
    /// Blocking worker did not return normally.
    #[error("chip worker failed")]
    Worker(#[from] tokio::task::JoinError),
    /// Domain validation or exact arithmetic rejected the operation.
    #[error(transparent)]
    Chip(#[from] ChipError),
}

/// Runs a custom-table operation off-runtime, using the global eight-table cache.
///
/// Tables cover the global circulating cap; room inventories enforce tighter caps.
/// The closure receives a borrowed table and can return only owned results.
/// # Errors
/// Rejects excess concurrent jobs immediately, worker/cache failures and domain errors.
/// # Cancel Safety
/// Dropping the future cannot stop a started blocking job. Its permit stays inside
/// that job until completion, so cancellation cannot admit excess work or tables.
pub async fn with_custom_solver<ResultValue, Operation>(
    denominations: Denominations,
    operation: Operation,
) -> Result<ResultValue, ChipServiceError>
where
    ResultValue: Send + 'static,
    Operation: FnOnce(&ChangeTable) -> Result<ResultValue, ChipError> + Send + 'static,
{
    with_prepared_solver(denominations, move |lease| {
        operation(lease.table()).map_err(ChipServiceError::Chip)
    })
    .await
}

/// Prepares shared immutable actor ownership using the same pool and worker as borrowing.
/// Call before actor attachment, never while holding actor or registry locks.
/// # Errors
/// Returns transient Busy for worker/residency saturation, or worker/domain failures.
/// # Cancel Safety
/// The blocking job retains its worker permit until completion even if its requester drops.
pub async fn prepare_custom_solver(
    denominations: Denominations,
) -> Result<CustomSolverLease, ChipServiceError> {
    with_prepared_solver(denominations, Ok).await
}

async fn with_prepared_solver<ResultValue, Operation>(
    denominations: Denominations,
    operation: Operation,
) -> Result<ResultValue, ChipServiceError>
where
    ResultValue: Send + 'static,
    Operation: FnOnce(CustomSolverLease) -> Result<ResultValue, ChipServiceError> + Send + 'static,
{
    let permit = WORKER.try_acquire().map_err(|_| ChipServiceError::Busy)?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let cap = CirculatingCap::new(MAX_ROOM_CIRCULATING_VALUE)?;
        let cache = CACHE.get_or_init(|| Mutex::new(SolverCache::new(cap)));
        let lease = cache
            .lock()
            .map_err(|_| ChipServiceError::Poisoned)?
            .lease(&denominations)
            .map_err(|error| match error {
                SolverPoolError::Busy => ChipServiceError::Busy,
                SolverPoolError::Chip(error) => ChipServiceError::Chip(error),
            })?;
        operation(lease)
    })
    .await?
}
