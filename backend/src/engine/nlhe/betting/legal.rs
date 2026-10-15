//! One legality calculation shared by action validation and advertised bounds.

use super::{Action, BettingError, BettingPhase};
use crate::engine::{
    bounds::AmountBounds,
    ids::PlayerId,
    money::ChipAmount,
    nlhe::state::{HandPlayer, HandState, NlheState},
};

/// Current actor's legal numeric choices. Short all-ins are discrete, not ranges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LegalActions {
    /// An in-turn fold is always permitted before betting ends.
    pub can_fold: bool,
    /// No additional call is owed.
    pub can_check: bool,
    /// Exact additional call debit, capped by this player's remaining stack.
    pub call_amount: Option<ChipAmount>,
    /// Inclusive full opening targets; short opening all-ins use `all_in_to`.
    pub bet_to: Option<AmountBounds>,
    /// Inclusive full raise targets; short raises use `all_in_to`.
    pub raise_to: Option<AmountBounds>,
    /// Exact total street commitment for a currently legal all-in action.
    pub all_in_to: Option<ChipAmount>,
}

pub(super) struct Wager {
    pub(super) target: ChipAmount,
    maximum: ChipAmount,
    minimum: ChipAmount,
    current: ChipAmount,
    raise_open: bool,
    contested: bool,
}

impl Wager {
    pub(super) fn new(hand: &HandState, player: &HandPlayer) -> Result<Self, BettingError> {
        let round = hand.betting;
        let raise_open = match player.last_acted_wager {
            None => true,
            Some(last) => round.wager.checked_sub(last)? >= round.full_increment,
        };
        Ok(Self {
            target: round
                .call_target(&hand.players)
                .max(player.street_committed),
            maximum: player.street_committed.checked_add(player.stack)?,
            minimum: round.wager.checked_add(round.full_increment)?,
            current: round.wager,
            raise_open,
            contested: hand
                .players
                .iter()
                .filter(|player| player.can_act())
                .count()
                >= 2,
        })
    }

    pub(super) fn validate(
        &self,
        action: Action,
        player: &HandPlayer,
    ) -> Result<ChipAmount, BettingError> {
        let target = match action {
            Action::Fold => return Ok(player.street_committed),
            Action::Check => {
                if self.target > player.street_committed {
                    return Err(BettingError::CheckFacingWager);
                }
                return Ok(player.street_committed);
            }
            Action::Call => {
                if self.target == player.street_committed {
                    return Err(BettingError::CallWithoutWager);
                }
                return Ok(self.target.min(self.maximum));
            }
            Action::BetTo(target) => {
                if self.current != ChipAmount::ZERO {
                    return Err(BettingError::BetFacingWager);
                }
                target
            }
            Action::RaiseTo(target) => {
                if self.current == ChipAmount::ZERO {
                    return Err(BettingError::RaiseWithoutWager);
                }
                target
            }
            Action::AllIn => {
                if self.maximum <= self.target {
                    return Ok(self.maximum);
                }
                self.maximum
            }
        };
        if target > self.maximum {
            return Err(BettingError::InsufficientStack);
        }
        if !self.contested {
            return Err(BettingError::DrySidePot);
        }
        if !self.raise_open {
            return Err(BettingError::RaiseClosed);
        }
        if target <= self.current || (target < self.minimum && target != self.maximum) {
            return Err(BettingError::BelowMinimum);
        }
        Ok(target)
    }
}

impl HandState {
    pub(super) fn actor(&self, principal: PlayerId) -> Result<&HandPlayer, BettingError> {
        let player = self
            .players
            .iter()
            .find(|player| player.participant.player_id() == principal)
            .ok_or(BettingError::UnknownPlayer)?;
        match self.betting.phase() {
            BettingPhase::Complete(_) => Err(BettingError::BettingComplete),
            BettingPhase::Acting(seat) if seat == player.seat => Ok(player),
            BettingPhase::Acting(_) => Err(BettingError::OutOfTurn),
        }
    }
}

impl NlheState {
    /// Computes choices only for the separately authorized current actor.
    /// # Errors
    /// Rejects absent/finished hands, unknown players, other seats or invalid arithmetic.
    pub fn legal_actions(&self, principal: PlayerId) -> Result<LegalActions, BettingError> {
        let hand = self.hand.as_ref().ok_or(BettingError::NoHand)?;
        let player = hand.actor(principal)?;
        let wager = Wager::new(hand, player)?;
        let to_call = wager.target.checked_sub(player.street_committed)?;
        let range = if wager.contested && wager.raise_open && wager.maximum >= wager.minimum {
            Some(AmountBounds::new(wager.minimum, wager.maximum)?)
        } else {
            None
        };
        Ok(LegalActions {
            can_fold: true,
            can_check: to_call == ChipAmount::ZERO,
            call_amount: (to_call > ChipAmount::ZERO).then_some(to_call.min(player.stack)),
            bet_to: if wager.current == ChipAmount::ZERO {
                range
            } else {
                None
            },
            raise_to: if wager.current > ChipAmount::ZERO {
                range
            } else {
                None
            },
            all_in_to: (wager.maximum <= wager.target || (wager.contested && wager.raise_open))
                .then_some(wager.maximum),
        })
    }
}
