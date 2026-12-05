//! Room-sized search state and the original sound candidate bounds.

use super::{
    SettlementError,
    frame::{Cursor, Frame, Node, Work},
};
use crate::engine::chips::ChipError::{CountOverflow, SolverInvariant};

#[derive(Debug, Clone, Copy)]
pub(super) struct Credit {
    pub target: u64,
    pub remaining: u64,
    pub counts: [u32; 8],
}

#[derive(Debug, Clone)]
pub(super) struct Search {
    pub values: Vec<u64>,
    pub pool: Vec<u32>,
    pub credits: Vec<Credit>,
    pub refund: Option<Vec<u32>>,
}

impl Search {
    // Bounds guarantee stock/capacity and all products/sums <= 1,000,000.
    pub fn place(&mut self, seat: usize, choice: (usize, u32)) -> Result<(), SettlementError> {
        let (denomination, count) = choice;
        let coin = self.values.get(denomination).ok_or(SolverInvariant)?;
        *self.pool.get_mut(denomination).ok_or(SolverInvariant)? -= count;
        let credit = self.credits.get_mut(seat).ok_or(SolverInvariant)?;
        credit.remaining -= u64::from(count) * coin;
        *credit.counts.get_mut(denomination).ok_or(SolverInvariant)? += count;
        Ok(())
    }

    pub fn finish_units(&mut self) -> Result<Cursor, SettlementError> {
        let stock = *self.pool.first().ok_or(SolverInvariant)?;
        if self
            .credits
            .iter()
            .map(|credit| credit.remaining)
            .sum::<u64>()
            != u64::from(stock)
        {
            return Ok(Cursor::Backtrack);
        }
        for credit in &mut self.credits {
            *credit.counts.first_mut().ok_or(SolverInvariant)? +=
                u32::try_from(credit.remaining).map_err(|_| CountOverflow)?;
            credit.remaining = 0;
        }
        Ok(Cursor::Found)
    }

    pub fn enter(&self, node: Node) -> Result<Option<Frame>, SettlementError> {
        let Node {
            denomination,
            seat,
            work,
        } = node;
        let original = *self.credits.get(seat).ok_or(SolverInvariant)?;
        let stock = *self.pool.get(denomination).ok_or(SolverInvariant)?;
        let coin = *self.values.get(denomination).ok_or(SolverInvariant)?;
        let (minimum, maximum) = match work {
            Work::Retain { minimum } => {
                let source = self.refund.as_ref().ok_or(SolverInvariant)?;
                let owned = *source.get(denomination).ok_or(SolverInvariant)?;
                let lower: u64 = source
                    .iter()
                    .zip(&self.values)
                    .take(denomination)
                    .map(|(&count, &value)| u64::from(count) * value)
                    .sum();
                let minimum = minimum.saturating_sub(lower).div_ceil(coin);
                let maximum = u64::from(owned).min(original.remaining / coin);
                if minimum > maximum {
                    return Ok(None);
                }
                (minimum, if denomination == 0 { minimum } else { maximum })
            }
            Work::Distribute => {
                let lower: u64 = self
                    .pool
                    .iter()
                    .zip(&self.values)
                    .take(denomination)
                    .map(|(&count, &value)| u64::from(count) * value)
                    .sum();
                let available = lower + u64::from(stock) * coin;
                if self.credits.iter().enumerate().any(|(index, credit)| {
                    let capacity = if index < seat { lower } else { available };
                    credit.remaining > capacity
                }) {
                    return Ok(None);
                }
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
                    return Ok(None);
                }
                (minimum, maximum)
            }
        };
        Ok(Some(Frame {
            node,
            counts: u32::try_from(minimum).map_err(|_| CountOverflow)?
                ..=u32::try_from(maximum).map_err(|_| CountOverflow)?,
            original,
            last: *self.credits.last().ok_or(SolverInvariant)?,
            stock,
        }))
    }
}
