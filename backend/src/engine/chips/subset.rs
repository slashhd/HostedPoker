//! Bounded subset selection: O(denominations * debit), at most the room value cap.

use super::{ChipAmount, ChipError, Inventory};

pub(super) fn select(
    inventory: &Inventory,
    debit: ChipAmount,
) -> Result<Option<Vec<u32>>, ChipError> {
    let target = usize::try_from(debit.value()).map_err(|_| ChipError::CirculatingLimit)?;
    let length = target.checked_add(1).ok_or(ChipError::CirculatingLimit)?;
    let mut available = Vec::new();
    available
        .try_reserve_exact(length)
        .map_err(|_| ChipError::Allocation)?;
    available.resize(length, -1i64);
    let mut predecessor = Vec::new();
    predecessor
        .try_reserve_exact(length)
        .map_err(|_| ChipError::Allocation)?;
    predecessor.resize(length, None);
    *available.first_mut().ok_or(ChipError::SolverInvariant)? = 0;
    for (index, (&coin, &count)) in inventory
        .denominations()
        .values()
        .iter()
        .zip(inventory.counts())
        .enumerate()
    {
        if coin > debit.value() || count == 0 {
            continue;
        }
        let coin = usize::try_from(coin).map_err(|_| ChipError::CirculatingLimit)?;
        for amount in 0..=target {
            let current = *available.get(amount).ok_or(ChipError::SolverInvariant)?;
            let next = if current >= 0 {
                i64::from(count)
            } else if let Some(prior) = amount.checked_sub(coin) {
                let left = *available.get(prior).ok_or(ChipError::SolverInvariant)?;
                if left > 0 {
                    *predecessor
                        .get_mut(amount)
                        .ok_or(ChipError::SolverInvariant)? =
                        Some(u8::try_from(index).map_err(|_| ChipError::SolverInvariant)?);
                    left - 1
                } else {
                    -1
                }
            } else {
                -1
            };
            *available
                .get_mut(amount)
                .ok_or(ChipError::SolverInvariant)? = next;
        }
        if *available.get(target).ok_or(ChipError::SolverInvariant)? >= 0 {
            let mut selected = vec![0u32; inventory.counts().len()];
            let mut remaining = target;
            while remaining != 0 {
                let index = usize::from(
                    predecessor
                        .get(remaining)
                        .copied()
                        .flatten()
                        .ok_or(ChipError::SolverInvariant)?,
                );
                let count = selected.get_mut(index).ok_or(ChipError::SolverInvariant)?;
                *count = count.checked_add(1).ok_or(ChipError::CountOverflow)?;
                let coin = *inventory
                    .denominations()
                    .values()
                    .get(index)
                    .ok_or(ChipError::SolverInvariant)?;
                remaining = remaining
                    .checked_sub(usize::try_from(coin).map_err(|_| ChipError::SolverInvariant)?)
                    .ok_or(ChipError::SolverInvariant)?;
            }
            return Ok(Some(selected));
        }
    }
    Ok(None)
}
