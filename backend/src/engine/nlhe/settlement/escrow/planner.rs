//! Complete, deterministic no-exchange planning for one physical room.
//!
//! Inputs are aligned physical seats (2..=10), with one common profile/cap and
//! at most one unmatched refund. Credits total award + refund, not `end_stack`.
//! Numeric eligibility and seat identity/alignment belong to the caller.
//!
//! A refund reserves K from its original source, with refund <= value(K) <=
//! refund + award. The remaining source joins the pool and K reduces that seat's
//! combined target. All non-unit K choices are searched; only the minimum needed
//! source units are reserved, since additional units can come from the pool.
//!
//! Search visits denominations descending, seats ascending, counts ascending.
//! One budget unit enters a node (including pruning/terminal work and its first
//! candidate), or restores one parent frame and tries its next candidate. Unlike
//! the recursive test oracle, backtracking is charged, never an unbounded unwind.
//! Each unit does O(seats + denominations) work, bounded by 10 seats and 8 values,
//! independent of amounts/counts. Validation and successful materialization cost
//! O(seats * denominations) outside the budget. A zero budget makes no progress.
//! Exhausted publishes nothing and MUST NOT authorize an exchange; advance the
//! same owned planner to resume. Impossible means all branches are ruled out.
//!
//! Storage is O(seats * denominations), independent of amounts/chip counts. The
//! preallocated DFS stack holds at most D refund + (S - 1) * (D - 1) allocation
//! frames, plus one pending node: at most S * D altogether. Each frame saves
//! only two fixed-width credit records, one stock count and its next candidate.
//! No search-state cloning or allocation happens per node. Found/Impossible
//! remain terminal on subsequent calls (Found materializes owned output again).

use super::{Inventory, Settlement, SettlementError};
use crate::engine::{chips::ChipError::SolverInvariant, money::ChipAmount, types::SeatCount};
use frame::{Cursor, Frame, Node, Work};
use search::{Credit, Search};

mod frame;
#[cfg(test)]
mod reference;
mod search;
#[cfg(test)]
mod tests;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum SearchOutcome<T> {
    Found(T),
    Impossible,
    Exhausted,
}

/// Owns the validated room state and the exact next DFS operation.
#[derive(Debug, Clone)]
pub(super) struct Planner {
    inventory: Inventory,
    search: Search,
    frames: Vec<Frame>,
    cursor: Cursor,
}

impl Planner {
    /// Validate inputs before any search; no caller-owned data is retained.
    pub(super) fn new(
        sources: &[&Inventory],
        results: &[Settlement],
    ) -> Result<Self, SettlementError> {
        SeatCount::new(u32::try_from(sources.len()).map_err(|_| SettlementError::InvalidTerminal)?)
            .map_err(|_| SettlementError::InvalidTerminal)?;
        if sources.len() != results.len() {
            return Err(SettlementError::InvalidTerminal);
        }
        let mut inventory = sources
            .first()
            .ok_or(SettlementError::InvalidTerminal)?
            .empty();
        let mut credits = Vec::with_capacity(sources.len());
        let mut total = ChipAmount::ZERO;
        let mut refund = None;
        let mut root = Node {
            denomination: 0,
            seat: 0,
            work: Work::Distribute,
        };
        for (seat, (source, result)) in sources.iter().zip(results).enumerate() {
            inventory = inventory.merge(source)?;
            let target = result.award().checked_add(result.refund())?;
            total = total.checked_add(target)?;
            if result.refund() > ChipAmount::ZERO {
                if refund.is_some() || result.refund() > source.value() {
                    return Err(SettlementError::InvalidTerminal);
                }
                refund = Some(source.counts().to_vec());
                root.seat = seat;
                root.work = Work::Retain {
                    minimum: result.refund().value(),
                };
            }
            credits.push(Credit {
                target: target.value(),
                remaining: target.value(),
                counts: [0; 8],
            });
        }
        if total != inventory.value() {
            return Err(SettlementError::InvalidTerminal);
        }
        let width = inventory.counts().len();
        root.denomination = width - 1;
        let search = Search {
            values: inventory.denominations().values().to_vec(),
            pool: inventory.counts().to_vec(),
            credits,
            refund,
        };
        Ok(Self {
            inventory,
            search,
            frames: Vec::with_capacity(sources.len() * width),
            cursor: Cursor::Enter(root),
        })
    }

    /// Execute at most `node_budget` bounded DFS operations, retaining progress.
    pub(super) fn advance(
        &mut self,
        node_budget: u64,
    ) -> Result<SearchOutcome<Vec<Inventory>>, SettlementError> {
        let mut remaining = node_budget;
        loop {
            match self.cursor {
                Cursor::Found => return self.materialize().map(SearchOutcome::Found),
                Cursor::Impossible => return Ok(SearchOutcome::Impossible),
                Cursor::Enter(_) | Cursor::Backtrack => {}
            }
            if remaining == 0 {
                return Ok(SearchOutcome::Exhausted);
            }
            remaining -= 1;
            let frame = match self.cursor {
                Cursor::Enter(Node {
                    denomination: 0,
                    work: Work::Distribute,
                    ..
                }) => {
                    self.cursor = self.search.finish_units()?;
                    continue;
                }
                Cursor::Enter(node) => self.search.enter(node)?,
                Cursor::Backtrack => {
                    let Some(frame) = self.frames.pop() else {
                        self.cursor = Cursor::Impossible;
                        continue;
                    };
                    Some(frame)
                }
                Cursor::Found | Cursor::Impossible => return Err(SolverInvariant.into()),
            };
            self.cursor = match frame {
                Some(mut frame) => match frame.resume(&mut self.search)? {
                    Some(node) => {
                        self.frames.push(frame);
                        Cursor::Enter(node)
                    }
                    None => Cursor::Backtrack,
                },
                None => Cursor::Backtrack,
            };
        }
    }

    fn materialize(&self) -> Result<Vec<Inventory>, SettlementError> {
        let width = self.inventory.counts().len();
        let mut allocated = self.inventory.empty();
        let mut output = Vec::with_capacity(self.search.credits.len());
        for credit in &self.search.credits {
            let paid = self
                .inventory
                .with_counts(credit.counts.get(..width).ok_or(SolverInvariant)?)?;
            if paid.value().value() != credit.target {
                return Err(SolverInvariant.into());
            }
            allocated = allocated.merge(&paid)?;
            output.push(paid);
        }
        if allocated != self.inventory {
            return Err(SolverInvariant.into());
        }
        Ok(output)
    }
}

#[cfg(test)]
pub(super) fn plan(
    sources: &[&Inventory],
    results: &[Settlement],
    node_budget: u64,
) -> Result<SearchOutcome<Vec<Inventory>>, SettlementError> {
    Planner::new(sources, results)?.advance(node_budget)
}
