//! Original recursive search, retained only as a deterministic test oracle.
//!
//! Inputs are aligned physical seats (2..=10), with one common profile/cap and
//! at most one unmatched refund. Credits total award + refund, not `end_stack`.
//! Counts are conserved across all destinations. Numeric eligibility and seat
//! identity/alignment belong to the caller; this module never changes results.
//!
//! A refund reserves K from its original source, with refund <= value(K) <=
//! refund + award. The remaining source joins the pool and K reduces that seat's
//! combined target. All non-unit K choices are searched; only the minimum needed
//! source units are reserved, since additional units can come from the pool.
//!
//! Search visits denominations descending, seats ascending, counts ascending.
//! Each recursive search entry, including pruned and terminal entries, costs one
//! node. Validation/materialization cost O(seats * denominations) outside that
//! budget. Exhausted publishes nothing and MUST NOT authorize an exchange.
//! Impossible means every branch was searched or soundly pruned.
//!
//! State is room-sized, with no storage scaling with amounts or chip counts.
//! At most seats * denominations search frames coexist: refund has D frames,
//! allocation (S - 1) * (D - 1) + 1; the last seat's count is forced inline.
//! Retrying restarts the deterministic prefix, so equal budgets make no progress.
//! Increasing budgets repeats earlier work; continuation would retain the DFS
//! frames/cursors and room state. Neither continuation nor threading lives here.

use super::{Inventory, Settlement, SettlementError};
use crate::engine::{
    chips::ChipError::{CountOverflow, SolverInvariant},
    money::ChipAmount,
    types::SeatCount,
};

use super::SearchOutcome;

/// Plan all seat credits atomically; malformed inputs are errors, not impossibility.
pub(super) fn plan(
    sources: &[&Inventory],
    results: &[Settlement],
    node_budget: u64,
) -> Result<SearchOutcome<Vec<Inventory>>, SettlementError> {
    SeatCount::new(u32::try_from(sources.len()).map_err(|_| SettlementError::InvalidTerminal)?)
        .map_err(|_| SettlementError::InvalidTerminal)?;
    if sources.len() != results.len() {
        return Err(SettlementError::InvalidTerminal);
    }
    let mut pool = sources
        .first()
        .ok_or(SettlementError::InvalidTerminal)?
        .empty();
    let mut credits = Vec::with_capacity(sources.len());
    let mut total = ChipAmount::ZERO;
    let mut refund = None;
    for (seat, (source, result)) in sources.iter().zip(results).enumerate() {
        pool = pool.merge(source)?;
        let target = result.award().checked_add(result.refund())?;
        total = total.checked_add(target)?;
        if result.refund() > ChipAmount::ZERO {
            if refund.is_some() || result.refund() > source.value() {
                return Err(SettlementError::InvalidTerminal);
            }
            refund = Some(Refund {
                seat,
                source,
                minimum: result.refund().value(),
            });
        }
        credits.push(Credit {
            remaining: target.value(),
            counts: [0; 8],
        });
    }
    if total != pool.value() {
        return Err(SettlementError::InvalidTerminal);
    }
    let width = pool.counts().len();
    let mut search = Search {
        values: pool.denominations().values(),
        pool: pool.counts().to_vec(),
        credits,
        budget: node_budget,
    };
    let outcome = match refund {
        Some(refund) => search.retain(width - 1, refund)?,
        None => search.distribute(width - 1, 0)?,
    };
    match outcome {
        SearchOutcome::Impossible => return Ok(SearchOutcome::Impossible),
        SearchOutcome::Exhausted => return Ok(SearchOutcome::Exhausted),
        SearchOutcome::Found(()) => {}
    }
    let mut allocated = pool.empty();
    let mut output = Vec::with_capacity(sources.len());
    for (credit, result) in search.credits.into_iter().zip(results) {
        let paid = pool.with_counts(credit.counts.get(..width).ok_or(SolverInvariant)?)?;
        if paid.value() != result.award().checked_add(result.refund())? {
            return Err(SolverInvariant.into());
        }
        allocated = allocated.merge(&paid)?;
        output.push(paid);
    }
    if allocated != pool {
        return Err(SolverInvariant.into());
    }
    Ok(SearchOutcome::Found(output))
}

#[derive(Clone, Copy)]
struct Credit {
    remaining: u64,
    counts: [u32; 8],
}

#[derive(Clone, Copy)]
struct Refund<'a> {
    seat: usize,
    source: &'a Inventory,
    minimum: u64,
}

struct Search<'a> {
    values: &'a [u64],
    pool: Vec<u32>,
    credits: Vec<Credit>,
    budget: u64,
}

impl Search<'_> {
    fn visit(&mut self) -> bool {
        if self.budget == 0 {
            return false;
        }
        self.budget -= 1;
        true
    }

    // Callers bound count by both stock and destination capacity. All products,
    // sums and count updates are bounded by the validated pool value <= 1,000,000.
    fn place(&mut self, seat: usize, choice: (usize, u32)) -> Result<(), SettlementError> {
        let (denomination, count) = choice;
        let coin = self.values.get(denomination).ok_or(SolverInvariant)?;
        *self.pool.get_mut(denomination).ok_or(SolverInvariant)? -= count;
        let credit = self.credits.get_mut(seat).ok_or(SolverInvariant)?;
        credit.remaining -= u64::from(count) * coin;
        *credit.counts.get_mut(denomination).ok_or(SolverInvariant)? += count;
        Ok(())
    }

    fn retain(
        &mut self,
        denomination: usize,
        refund: Refund<'_>,
    ) -> Result<SearchOutcome<()>, SettlementError> {
        if !self.visit() {
            return Ok(SearchOutcome::Exhausted);
        }
        let original = *self.credits.get(refund.seat).ok_or(SolverInvariant)?;
        let stock = *self.pool.get(denomination).ok_or(SolverInvariant)?;
        let coin = *self.values.get(denomination).ok_or(SolverInvariant)?;
        let owned = *refund
            .source
            .counts()
            .get(denomination)
            .ok_or(SolverInvariant)?;
        let lower: u64 = refund
            .source
            .counts()
            .iter()
            .zip(self.values)
            .take(denomination)
            .map(|(&count, &value)| u64::from(count) * value)
            .sum();
        let minimum = refund.minimum.saturating_sub(lower).div_ceil(coin);
        let maximum = u64::from(owned).min(original.remaining / coin);
        if minimum > maximum {
            return Ok(SearchOutcome::Impossible);
        }
        let maximum = if denomination == 0 { minimum } else { maximum };
        let minimum = u32::try_from(minimum).map_err(|_| CountOverflow)?;
        let maximum = u32::try_from(maximum).map_err(|_| CountOverflow)?;
        for count in minimum..=maximum {
            self.place(refund.seat, (denomination, count))?;
            let outcome = if denomination == 0 {
                self.distribute(self.values.len() - 1, 0)?
            } else {
                self.retain(
                    denomination - 1,
                    Refund {
                        minimum: refund.minimum.saturating_sub(u64::from(count) * coin),
                        ..refund
                    },
                )?
            };
            match outcome {
                SearchOutcome::Found(()) | SearchOutcome::Exhausted => return Ok(outcome),
                SearchOutcome::Impossible => {}
            }
            *self.credits.get_mut(refund.seat).ok_or(SolverInvariant)? = original;
            *self.pool.get_mut(denomination).ok_or(SolverInvariant)? = stock;
        }
        Ok(SearchOutcome::Impossible)
    }

    fn distribute(
        &mut self,
        denomination: usize,
        seat: usize,
    ) -> Result<SearchOutcome<()>, SettlementError> {
        if !self.visit() {
            return Ok(SearchOutcome::Exhausted);
        }
        let stock = *self.pool.get(denomination).ok_or(SolverInvariant)?;
        if denomination == 0 {
            if self
                .credits
                .iter()
                .map(|credit| credit.remaining)
                .sum::<u64>()
                != u64::from(stock)
            {
                return Ok(SearchOutcome::Impossible);
            }
            for credit in &mut self.credits {
                *credit.counts.first_mut().ok_or(SolverInvariant)? +=
                    u32::try_from(credit.remaining).map_err(|_| CountOverflow)?;
                credit.remaining = 0;
            }
            return Ok(SearchOutcome::Found(()));
        }
        let coin = *self.values.get(denomination).ok_or(SolverInvariant)?;
        let lower: u64 = self
            .pool
            .iter()
            .zip(self.values)
            .take(denomination)
            .map(|(&count, &value)| u64::from(count) * value)
            .sum();
        let available = lower + u64::from(stock) * coin;
        if self.credits.iter().enumerate().any(|(index, credit)| {
            let capacity = if index < seat { lower } else { available };
            credit.remaining > capacity
        }) {
            return Ok(SearchOutcome::Impossible);
        }
        let original = *self.credits.get(seat).ok_or(SolverInvariant)?;
        let last = *self.credits.last().ok_or(SolverInvariant)?;
        let later: u64 = self
            .credits
            .iter()
            .skip(seat + 1)
            .map(|credit| credit.remaining / coin)
            .sum();
        let minimum = u64::from(stock)
            .saturating_sub(later)
            .max(original.remaining.saturating_sub(lower).div_ceil(coin));
        let maximum = u64::from(stock).min(original.remaining / coin);
        if minimum > maximum {
            return Ok(SearchOutcome::Impossible);
        }
        let minimum = u32::try_from(minimum).map_err(|_| CountOverflow)?;
        let maximum = u32::try_from(maximum).map_err(|_| CountOverflow)?;
        for count in minimum..=maximum {
            self.place(seat, (denomination, count))?;
            let outcome = if seat + 2 == self.credits.len() {
                self.place(seat + 1, (denomination, stock - count))?;
                self.distribute(denomination - 1, 0)?
            } else {
                self.distribute(denomination, seat + 1)?
            };
            match outcome {
                SearchOutcome::Found(()) | SearchOutcome::Exhausted => return Ok(outcome),
                SearchOutcome::Impossible => {}
            }
            *self.credits.get_mut(seat).ok_or(SolverInvariant)? = original;
            *self.credits.last_mut().ok_or(SolverInvariant)? = last;
            *self.pool.get_mut(denomination).ok_or(SolverInvariant)? = stock;
        }
        Ok(SearchOutcome::Impossible)
    }
}
