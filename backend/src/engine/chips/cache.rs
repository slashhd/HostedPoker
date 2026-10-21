//! Synchronous immutable solver pool with bounded cache ownership and live reuse.

use super::{
    ChangeTable, ChipError, CirculatingCap, CustomSolverLease, Denominations, SolverPoolError,
    lease::{Resident, ResidentPermit},
};
use crate::engine::money::Counter;
use std::sync::{
    Arc, Weak,
    atomic::{AtomicUsize, Ordering},
};

/// At most eight cache-owned tables with one fixed cap and canonical sorted keys.
///
/// Leases may survive FIFO eviction. All live/building residents share a budget of
/// at most 136 tables (544,000,544 DP backing bytes at cap 1M, not an RSS bound).
#[derive(Debug)]
pub struct SolverCache {
    cap: CirculatingCap,
    tables: Vec<Arc<Resident>>,
    index: Vec<(Denominations, Weak<Resident>)>,
    live: Arc<AtomicUsize>,
    limit: usize,
    builds: Counter,
}

impl SolverCache {
    /// Creates an empty cache with a fixed query/allocation cap.
    #[must_use]
    pub fn new(cap: CirculatingCap) -> Self {
        Self::with_resident_limit(cap, 136)
    }

    /// Creates a pool with a smaller residency budget, clamped to the service maximum.
    #[must_use]
    pub fn with_resident_limit(cap: CirculatingCap, limit: usize) -> Self {
        Self {
            cap,
            tables: Vec::new(),
            index: Vec::new(),
            live: Arc::new(AtomicUsize::new(0)),
            limit: limit.min(136),
            builds: Counter::new(0),
        }
    }

    /// Number of cache-owned tables, excluding evicted active leases.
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

    /// Number of distinct live or building residents, including evicted leases.
    #[must_use]
    pub fn resident_count(&self) -> usize {
        self.live.load(Ordering::SeqCst)
    }

    /// Number of bounded weak keys; dead keys are pruned on every miss.
    #[must_use]
    pub const fn indexed_count(&self) -> usize {
        self.index.len()
    }

    /// Whether these canonical denominations already have a table.
    #[must_use]
    pub fn contains(&self, denominations: &Denominations) -> bool {
        self.tables
            .iter()
            .any(|resident| resident.table.denominations() == denominations)
    }

    /// Borrows a cached table, building it synchronously on a miss.
    /// Service adapters must call this on their bounded blocking worker.
    /// # Errors
    /// Returns Busy on residency exhaustion, or checked construction failures.
    pub fn table(
        &mut self,
        denominations: &Denominations,
    ) -> Result<&ChangeTable, SolverPoolError> {
        let index = self.prepare(denominations)?;
        Ok(&self
            .tables
            .get(index)
            .ok_or(ChipError::SolverInvariant)?
            .table)
    }

    /// Retains one immutable resident beyond cache eviction without copying DP data.
    /// Service adapters must prepare on the existing bounded blocking worker.
    /// # Errors
    /// Returns Busy before allocation on residency exhaustion, or construction failures.
    pub fn lease(
        &mut self,
        denominations: &Denominations,
    ) -> Result<CustomSolverLease, SolverPoolError> {
        let index = self.prepare(denominations)?;
        Ok(CustomSolverLease(Arc::clone(
            self.tables.get(index).ok_or(ChipError::SolverInvariant)?,
        )))
    }

    fn prepare(&mut self, denominations: &Denominations) -> Result<usize, SolverPoolError> {
        self.prepare_with(denominations, ChangeTable::custom)
    }

    fn prepare_with(
        &mut self,
        denominations: &Denominations,
        build: impl FnOnce(&Denominations, CirculatingCap) -> Result<ChangeTable, ChipError>,
    ) -> Result<usize, SolverPoolError> {
        let cached = self
            .tables
            .iter()
            .position(|resident| resident.table.denominations() == denominations);
        if let Some(index) = cached {
            return Ok(index);
        }
        if !self.tables.is_empty() && (self.tables.len() == 8 || self.tables.len() == self.limit) {
            self.tables.remove(0);
        }
        self.index.retain(|(_, weak)| weak.strong_count() > 0);
        self.tables
            .try_reserve(1)
            .map_err(|_| ChipError::Allocation)?;
        let reused = self
            .index
            .iter()
            .find(|(key, _)| key == denominations)
            .and_then(|(_, weak)| weak.upgrade());
        let resident = reused.map_or_else(
            || -> Result<Arc<Resident>, SolverPoolError> {
                let permit = ResidentPermit::acquire(&self.live, self.limit)?;
                self.index.retain(|(_, weak)| weak.strong_count() > 0);
                self.index
                    .try_reserve(1)
                    .map_err(|_| ChipError::Allocation)?;
                let builds = self
                    .builds
                    .checked_add(Counter::new(1))
                    .map_err(ChipError::from)?;
                let table = build(denominations, self.cap)?;
                let resident = Arc::new(Resident {
                    table,
                    _permit: permit,
                });
                self.index
                    .push((denominations.clone(), Arc::downgrade(&resident)));
                self.builds = builds;
                Ok(resident)
            },
            Ok,
        )?;
        let index = self.tables.len();
        self.tables.push(resident);
        Ok(index)
    }
}

#[cfg(test)]
#[path = "cache_tests.rs"]
mod tests;
