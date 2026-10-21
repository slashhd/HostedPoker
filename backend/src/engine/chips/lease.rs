//! Opaque shared ownership and synchronous residency accounting.

use super::{ChangeTable, ChipError};
use std::{
    fmt,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};
use thiserror::Error;

/// Failure to obtain a bounded immutable custom solver.
#[derive(Debug, Error)]
pub enum SolverPoolError {
    /// Every resident slot is still owned or building; callers may retry later.
    #[error("custom solver residency is busy")]
    Busy,
    /// Exact solver construction failed.
    #[error(transparent)]
    Chip(#[from] ChipError),
}

/// Shared immutable solver ownership, with no table or Arc extraction.
pub struct CustomSolverLease(pub(super) Arc<Resident>);

impl Clone for CustomSolverLease {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl fmt::Debug for CustomSolverLease {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CustomSolverLease")
            .finish_non_exhaustive()
    }
}

impl CustomSolverLease {
    pub(crate) fn table(&self) -> &ChangeTable {
        &self.0.table
    }
}

#[derive(Debug)]
pub(super) struct Resident {
    pub table: ChangeTable,
    pub _permit: ResidentPermit,
}

#[derive(Debug)]
pub(super) struct ResidentPermit(Arc<AtomicUsize>);

impl ResidentPermit {
    pub fn acquire(live: &Arc<AtomicUsize>, limit: usize) -> Result<Self, SolverPoolError> {
        live.try_update(Ordering::SeqCst, Ordering::SeqCst, |count| {
            (count < limit).then(|| count + 1)
        })
        .map_err(|_| SolverPoolError::Busy)?;
        Ok(Self(Arc::clone(live)))
    }
}

impl Drop for ResidentPermit {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}
