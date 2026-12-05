//! DFS continuation and constant-size undo records.

use super::{
    SettlementError,
    search::{Credit, Search},
};
use crate::engine::chips::ChipError::SolverInvariant;
use std::ops::RangeInclusive;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Work {
    Retain { minimum: u64 },
    Distribute,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Node {
    pub denomination: usize,
    pub seat: usize,
    pub work: Work,
}

#[derive(Debug, Clone, Copy)]
pub(super) enum Cursor {
    Enter(Node),
    Backtrack,
    Found,
    Impossible,
}

#[derive(Debug, Clone)]
pub(super) struct Frame {
    pub node: Node,
    pub counts: RangeInclusive<u32>,
    pub original: Credit,
    pub last: Credit,
    pub stock: u32,
}

impl Frame {
    /// Restore one parent and select exactly one candidate, even across a pause.
    pub fn resume(&mut self, search: &mut Search) -> Result<Option<Node>, SettlementError> {
        let Node {
            denomination,
            seat,
            work,
        } = self.node;
        *search.credits.get_mut(seat).ok_or(SolverInvariant)? = self.original;
        *search.credits.last_mut().ok_or(SolverInvariant)? = self.last;
        *search.pool.get_mut(denomination).ok_or(SolverInvariant)? = self.stock;
        let Some(count) = self.counts.next() else {
            return Ok(None);
        };
        search.place(seat, (denomination, count))?;
        let node = match work {
            Work::Retain { minimum } => {
                if denomination == 0 {
                    Node {
                        denomination: search.values.len() - 1,
                        seat: 0,
                        work: Work::Distribute,
                    }
                } else {
                    let coin = *search.values.get(denomination).ok_or(SolverInvariant)?;
                    Node {
                        denomination: denomination - 1,
                        seat,
                        work: Work::Retain {
                            minimum: minimum.saturating_sub(u64::from(count) * coin),
                        },
                    }
                }
            }
            Work::Distribute => {
                if seat + 2 == search.credits.len() {
                    search.place(seat + 1, (denomination, self.stock - count))?;
                    Node {
                        denomination: denomination - 1,
                        seat: 0,
                        work,
                    }
                } else {
                    Node {
                        denomination,
                        seat: seat + 1,
                        work,
                    }
                }
            }
        };
        Ok(Some(node))
    }
}
