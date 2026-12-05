//! Explicit zero-stack grants on the existing next-hand roster only.

use super::{NlheState, StartError};
use crate::engine::{
    chips::ChangeTable,
    money::ChipAmount,
    nlhe::seating::{SeatIndex, SeatedPlayer},
    participants::Participant,
};

/// Rejection of an explicit between-hand rebuy, without changing the table.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RebuyError {
    /// A rebuy cannot top up an existing positive balance.
    #[error("rebuy requires a zero stack")]
    NonzeroStack,
    /// Hand, seat, buy-in, inventory or circulation validation failed.
    #[error(transparent)]
    State(#[from] StartError),
}

impl NlheState {
    /// Rebuys an existing zero-stack seat between hands, retaining its identity and availability.
    ///
    /// Inventory presence on the existing seat determines physical versus numeric mode.
    /// Physical automatic grants return their matching DP-free solver, at the configured
    /// cap, for the caller to retain before the next hand. Custom grants use the fixed
    /// template and the caller's existing custom solver. Numeric grants retain no inventory.
    /// This does not start a hand, sit a player in, or modify any retained hand/result.
    ///
    /// # Errors
    /// Rejects every unresolved hand (including undealt reservations), unknown seats,
    /// nonzero stacks, invalid buy-ins or circulation overflow without mutation.
    pub fn rebuy(
        &mut self,
        seat: SeatIndex,
        buy_in: ChipAmount,
    ) -> Result<Option<ChangeTable>, RebuyError> {
        if self.hand.is_some() && self.lifecycle.committed().is_none() {
            return Err(StartError::HandInProgress.into());
        }
        let source = self
            .seats
            .get(seat.value())
            .and_then(Option::as_ref)
            .ok_or(StartError::UnknownSeat)?;
        if source.participant().starting_stack() != ChipAmount::ZERO {
            return Err(RebuyError::NonzeroStack);
        }
        let circulating = self
            .seats
            .iter()
            .flatten()
            .try_fold(ChipAmount::ZERO, |total, player| {
                total.checked_add(player.participant().starting_stack())
            })
            .map_err(StartError::from)?;
        let (inventory, solver) = source.inventory().map_or_else(
            || {
                self.config
                    .validate_admission(buy_in, circulating)
                    .map_err(StartError::from)?;
                Ok::<_, StartError>((None, None))
            },
            |_| {
                let (inventory, solver) = self
                    .config
                    .admit_with_solver(buy_in, circulating)
                    .map_err(StartError::from)?;
                Ok((Some(inventory), solver))
            },
        )?;
        let participant = source.participant();
        let replacement = SeatedPlayer::new(
            Participant::new(participant.player_id(), participant.user_id(), buy_in),
            inventory,
            source.availability(),
        )
        .map_err(StartError::from)?;
        self.set_seat(seat, Some(replacement))?;
        Ok(solver)
    }
}
