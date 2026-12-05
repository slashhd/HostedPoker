//! Source refunds precede pooled physical awards; numeric entitlements own eligibility.

use super::{ChangeTable, ChipError, HandState, Inventory, SettledPlayer, SettlementError};
use crate::engine::{chips::Payment, money::ChipAmount, settlement::Settlement};

mod planner;
#[cfg(test)]
mod tests;

use planner::{Planner, SearchOutcome};

/// Owns the exact search separately from the frozen numeric entitlements.
#[derive(Debug)]
pub(super) struct Allocation {
    players: Vec<SettledPlayer>,
    results: Vec<Settlement>,
    planner: Option<Planner>,
}

impl Allocation {
    pub(super) fn new(
        hand: &HandState,
        results: &[Settlement],
        solvers: &[&ChangeTable],
    ) -> Result<Self, SettlementError> {
        if hand.players().len() != results.len() || results.is_empty() {
            return Err(SettlementError::InvalidTerminal);
        }
        let mut players = Vec::with_capacity(results.len());
        let mut sources = Vec::with_capacity(results.len());
        // Validate every solver before any fast proof or search can accept the terminal.
        for (player, result) in hand.players().iter().zip(results) {
            if player.participant().player_id() != result.player_id()
                || player
                    .stack()
                    .checked_add(result.award())?
                    .checked_add(result.refund())?
                    != result.end_stack()
                || result.refund() > player.committed()
            {
                return Err(SettlementError::InvalidTerminal);
            }
            match (player.inventory(), player.contribution_inventory()) {
                (Some(stack), Some(source)) => {
                    if stack.value() != player.stack() || source.value() != player.committed() {
                        return Err(SettlementError::InvalidTerminal);
                    }
                    let solver = solvers
                        .iter()
                        .find(|solver| solver.denominations() == stack.denominations())
                        .ok_or(SettlementError::MissingSolver)?;
                    solver.cap().check(result.end_stack())?;
                    stack.empty().merge(source)?;
                    sources.push(source);
                }
                (None, None) => {}
                (None, Some(_)) | (Some(_), None) => {
                    return Err(ChipError::InventoryMismatch.into());
                }
            }
            players.push(SettledPlayer {
                seat: player.seat(),
                player_id: result.player_id(),
                stack: result.end_stack(),
                inventory: player.inventory().cloned(),
            });
        }
        let planner = if sources.is_empty() {
            None
        } else {
            if sources.len() != results.len() {
                return Err(ChipError::InventoryMismatch.into());
            }
            let first = sources.first().ok_or(SettlementError::InvalidTerminal)?;
            let pool = sources
                .iter()
                .try_fold(first.empty(), |pool, source| pool.merge(source))?;
            let mut destinations = results.iter().enumerate().filter(|(_, result)| {
                result.award() > ChipAmount::ZERO || result.refund() > ChipAmount::ZERO
            });
            match (destinations.next(), destinations.next()) {
                (Some((index, result)), None) => {
                    // All chips go to one seat, including its whole refund source.
                    // No source split or combinatorial search is necessary.
                    if pool.value() != result.award().checked_add(result.refund())? {
                        return Err(SettlementError::InvalidTerminal);
                    }
                    let player = players
                        .get_mut(index)
                        .ok_or(SettlementError::InvalidTerminal)?;
                    player.inventory = Some(
                        player
                            .inventory
                            .as_ref()
                            .ok_or(ChipError::InventoryMismatch)?
                            .merge(&pool)?,
                    );
                    None
                }
                (_, Some(_)) | (None, None) => Some(Planner::new(&sources, results)?),
            }
        };
        Ok(Self {
            players,
            results: results.to_vec(),
            planner,
        })
    }

    pub(super) const fn ready(&self) -> bool {
        self.planner.is_none()
    }

    pub(super) fn advance(
        &mut self,
        hand: &HandState,
        solvers: &[&ChangeTable],
    ) -> Result<Option<Vec<SettledPlayer>>, SettlementError> {
        let Some(planner) = &mut self.planner else {
            return Ok(Some(self.players.clone()));
        };
        // Tests force continuation without exposing a production tuning knob.
        let budget = if cfg!(test) { 1 } else { 4096 };
        match planner.advance(budget)? {
            SearchOutcome::Exhausted => Ok(None),
            SearchOutcome::Impossible => exchange(hand, &self.results, solvers).map(Some),
            SearchOutcome::Found(credits) => {
                if credits.len() != self.players.len() {
                    return Err(ChipError::SolverInvariant.into());
                }
                let mut players = self.players.clone();
                for (player, credit) in players.iter_mut().zip(credits) {
                    let inventory = player
                        .inventory
                        .as_ref()
                        .ok_or(ChipError::InventoryMismatch)?
                        .merge(&credit)?;
                    if inventory.value() != player.stack {
                        return Err(ChipError::SolverInvariant.into());
                    }
                    player.inventory = Some(inventory);
                }
                Ok(Some(players))
            }
        }
    }
}

fn exchange(
    hand: &HandState,
    results: &[Settlement],
    solvers: &[&ChangeTable],
) -> Result<Vec<SettledPlayer>, SettlementError> {
    let first = hand
        .players()
        .first()
        .ok_or(SettlementError::InvalidTerminal)?;
    let mut pool = first.inventory().map(Inventory::empty);
    let sole_winner = results
        .iter()
        .filter(|result| result.award() > ChipAmount::ZERO)
        .count()
        == 1;
    let mut payouts = Vec::with_capacity(hand.players().len());
    for (player, result) in hand.players().iter().zip(results) {
        let mut award = result.award();
        let inventory = match (player.inventory(), player.contribution_inventory(), &pool) {
            (None, None, None) => None,
            (Some(stack), Some(source), Some(matched)) => {
                if stack.value() != player.stack() || source.value() != player.committed() {
                    return Err(SettlementError::InvalidTerminal);
                }
                let solver = solvers
                    .iter()
                    .find(|solver| solver.denominations() == stack.denominations())
                    .ok_or(SettlementError::MissingSolver)?;
                solver.cap().check(result.end_stack())?;
                if sole_winner && award > ChipAmount::ZERO && result.refund() > ChipAmount::ZERO {
                    award = award.checked_sub(source.value().checked_sub(result.refund())?)?;
                    Some(stack.merge(source)?)
                } else {
                    let (contribution, refund) =
                        source.transfer(Payment::Automatic(result.refund()), solver)?;
                    pool = Some(matched.merge(&contribution)?);
                    Some(stack.merge(&refund)?)
                }
            }
            (None, None, Some(_))
            | (None, Some(_), _)
            | (Some(_), None, _)
            | (Some(_), Some(_), None) => return Err(ChipError::InventoryMismatch.into()),
        };
        payouts.push((
            SettledPlayer {
                seat: player.seat(),
                player_id: result.player_id(),
                stack: result.end_stack(),
                inventory,
            },
            award,
        ));
    }
    if let Some(mut pool) = pool {
        let solver = solvers
            .iter()
            .find(|solver| solver.denominations() == pool.denominations())
            .ok_or(SettlementError::MissingSolver)?;
        for (player, amount) in &mut payouts {
            let (remaining, award) = pool.transfer(Payment::Automatic(*amount), solver)?;
            let inventory = player
                .inventory
                .as_ref()
                .ok_or(ChipError::InventoryMismatch)?
                .merge(&award)?;
            if inventory.value() != player.stack {
                return Err(SettlementError::InvalidTerminal);
            }
            player.inventory = Some(inventory);
            pool = remaining;
        }
        if pool.value() != ChipAmount::ZERO {
            return Err(SettlementError::InvalidTerminal);
        }
    }
    Ok(payouts.into_iter().map(|(player, _)| player).collect())
}
