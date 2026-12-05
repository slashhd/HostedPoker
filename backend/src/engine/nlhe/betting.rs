//! Pure, transactional NLHE actions with per-player cumulative reopening.

mod action;
mod departure;
mod legal;
mod round;

pub use action::{Action, ActionRequest, BettingError};
pub use departure::{ActionOpportunity, DepartureOutcome};
pub use legal::LegalActions;
pub(super) use round::progress;
pub use round::{BettingEnd, BettingPhase, BettingRound};

use crate::engine::{
    chips::{ChipError, Payment},
    ids::PlayerId,
    money::ChipAmount,
    nlhe::state::NlheState,
    types::PlayerStatus,
};

impl NlheState {
    /// Validates intent/payment, then publishes chips, raise rights and legal progression.
    /// The principal must already be authorized by the owning room. No award is credited.
    /// # Errors
    /// Illegal actions, wrong turns and invalid physical selections leave the hand unchanged.
    pub fn apply_action(
        &mut self,
        principal: PlayerId,
        request: ActionRequest<'_>,
    ) -> Result<(), BettingError> {
        let hand = self.hand.as_ref().ok_or(BettingError::NoHand)?;
        let actor = hand.actor(principal)?;
        let target = legal::Wager::new(hand, actor)?.validate(request.action, actor)?;
        let debit = target.checked_sub(actor.street_committed)?;
        let mut player = actor.clone();
        if debit == ChipAmount::ZERO {
            if request.selection.is_some() {
                return Err(BettingError::UnexpectedPayment);
            }
        } else {
            let payment = request
                .selection
                .map_or(Payment::Automatic(debit), |counts| Payment::Manual {
                    debit,
                    counts,
                });
            player.inventory = match &actor.inventory {
                Some(inventory) => {
                    let (remaining, paid) = inventory
                        .transfer(payment, request.solver.ok_or(BettingError::MissingSolver)?)?;
                    player.contribution_inventory = Some(
                        actor
                            .contribution_inventory
                            .as_ref()
                            .ok_or(ChipError::InventoryMismatch)?
                            .merge(&paid)?,
                    );
                    Some(remaining)
                }
                None => match payment {
                    Payment::Automatic(_) => None,
                    Payment::Manual { .. } => return Err(ChipError::NumericSelection.into()),
                },
            };
        }
        player.stack = player.stack.checked_sub(debit)?;
        player.committed = player.committed.checked_add(debit)?;
        player.street_committed = target;
        player.status = match request.action {
            Action::Fold => PlayerStatus::Folded,
            Action::Check
            | Action::Call
            | Action::BetTo(_)
            | Action::RaiseTo(_)
            | Action::AllIn => {
                if player.stack == ChipAmount::ZERO {
                    PlayerStatus::AllIn
                } else {
                    PlayerStatus::Active
                }
            }
        };
        let mut round = hand.betting;
        if target > round.wager {
            let increment = target.checked_sub(round.wager)?;
            if increment >= round.full_increment {
                round.full_increment = increment;
            }
            round.wager = target;
        }
        player.last_acted_wager = Some(round.wager);
        let mut players = hand.players.clone();
        let destination = players
            .iter_mut()
            .find(|candidate| candidate.seat == player.seat)
            .ok_or(BettingError::UnknownPlayer)?;
        *destination = player;
        let mut candidate = hand.transaction_copy();
        progress(&mut candidate, players, round)?;
        let solvers: Vec<_> = request
            .settlement_solvers
            .iter()
            .copied()
            .chain(request.solver)
            .collect();
        self.accept_terminal(&candidate, &solvers)?;
        self.hand = Some(candidate);
        Ok(())
    }
}
