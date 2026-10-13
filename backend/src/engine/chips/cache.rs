//! Synchronous, bounded lending cache for exact custom solvers.

use super::{ChangeTable, ChipError, CirculatingCap, Denominations};
use crate::engine::money::Counter;

/// At most eight tables with one shared cap and canonical sorted-value keys.
///
/// FIFO eviction happens before allocation, so a ninth DP table is never retained.
/// References cannot survive a mutable cache lookup; tables cannot be cloned.
#[derive(Debug)]
pub struct SolverCache {
    cap: CirculatingCap,
    tables: Vec<ChangeTable>,
    builds: Counter,
}

impl SolverCache {
    /// Creates an empty cache with a fixed query/allocation cap.
    #[must_use]
    pub const fn new(cap: CirculatingCap) -> Self {
        Self {
            cap,
            tables: Vec::new(),
            builds: Counter::new(0),
        }
    }

    /// Number of resident DP tables.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.tables.len()
    }

    /// Whether no tables are resident.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.tables.is_empty()
    }

    /// Successful table builds since construction; cache hits do not increment it.
    #[must_use]
    pub const fn build_count(&self) -> Counter {
        self.builds
    }

    /// Whether these canonical denominations already have a table.
    #[must_use]
    pub fn contains(&self, denominations: &Denominations) -> bool {
        self.tables
            .iter()
            .any(|table| table.denominations() == denominations)
    }

    /// Borrows a cached table, building it synchronously on a miss.
    /// Service adapters must call this on their bounded blocking worker.
    /// # Errors
    /// Returns checked allocation/arithmetic failures from table construction.
    pub fn table(&mut self, denominations: &Denominations) -> Result<&ChangeTable, ChipError> {
        let cached = self
            .tables
            .iter()
            .position(|table| table.denominations() == denominations);
        let index = cached.map_or_else(
            || -> Result<usize, ChipError> {
                let builds = self.builds.checked_add(Counter::new(1))?;
                if self.tables.len() == 8 {
                    drop(self.tables.remove(0));
                }
                self.tables
                    .try_reserve(1)
                    .map_err(|_| ChipError::Allocation)?;
                let index = self.tables.len();
                self.tables
                    .push(ChangeTable::custom(denominations, self.cap)?);
                self.builds = builds;
                Ok(index)
            },
            Ok,
        )?;
        self.tables.get(index).ok_or(ChipError::SolverInvariant)
    }
}
