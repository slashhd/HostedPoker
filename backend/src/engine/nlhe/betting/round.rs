//! Round completion and internal runout, without pot refunds or awards.

use super::BettingError;
use crate::engine::{
    ids::PlayerId,
    money::ChipAmount,
    nlhe::{
        seating::{Positions, SeatIndex},
        state::{HandPlayer, HandState},
    },
    types::PlayerStatus,
};

/// The end of betting, when the engine can begin settlement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BettingEnd {
    /// At least two non-folded players and all five community cards.
    Showdown,
    /// The survivor wins without any further board runout or card reveal.
    Uncontested(PlayerId),
}

/// Exactly one authoritative action seat, or a terminal with no action seat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BettingPhase {
    /// Stable physical seat expected to act.
    Acting(SeatIndex),
    /// Betting has ended; contributions remain held for settlement.
    Complete(BettingEnd),
}

/// Current street wager and last full increment; never a global reopening flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BettingRound {
    pub(super) wager: ChipAmount,
    pub(super) full_increment: ChipAmount,
    big_blind: ChipAmount,
    phase: BettingPhase,
}

impl BettingRound {
    pub(in crate::engine::nlhe) const fn new(big_blind: ChipAmount, positions: Positions) -> Self {
        let after = if positions.button().value() == positions.small_blind().value() {
            positions.big_blind()
        } else {
            positions.button()
        };
        Self {
            wager: big_blind,
            full_increment: big_blind,
            big_blind,
            phase: BettingPhase::Acting(after),
        }
    }

    /// Authoritative action seat or unawarded betting terminal.
    #[must_use]
    pub const fn phase(&self) -> BettingPhase {
        self.phase
    }

    /// Total street wager; preflop includes the nominal BB even when posted short.
    #[must_use]
    pub const fn current_wager(&self) -> ChipAmount {
        self.wager
    }

    /// Minimum full increment, unchanged by every individual short all-in.
    #[must_use]
    pub const fn last_full_increment(&self) -> ChipAmount {
        self.full_increment
    }

    pub(super) fn call_target(&self, players: &[HandPlayer]) -> ChipAmount {
        if players.iter().filter(|player| player.can_act()).count() >= 2 {
            self.wager
        } else {
            players
                .iter()
                .filter(|player| player.is_live())
                .map(|player| player.street_committed)
                .max()
                .unwrap_or(ChipAmount::ZERO)
        }
    }

    fn required_actors<'a>(
        &self,
        players: &'a [HandPlayer],
    ) -> impl Iterator<Item = SeatIndex> + 'a {
        let contested = players.iter().filter(|player| player.can_act()).count() >= 2;
        let target = self.call_target(players);
        players
            .iter()
            .filter(move |player| {
                player.can_act()
                    && (player.street_committed < target
                        || (contested && player.last_acted_wager.is_none()))
            })
            .map(|player| player.seat)
    }

    fn next_actor(&self, players: &[HandPlayer], after: SeatIndex) -> Option<SeatIndex> {
        self.required_actors(players)
            .min_by_key(|seat| (*seat <= after, *seat))
    }

    pub(super) fn preserves_opportunity(&self, players: &[HandPlayer]) -> bool {
        match self.phase {
            BettingPhase::Acting(current) => {
                players.iter().filter(|player| player.is_live()).count() >= 2
                    && self.required_actors(players).any(|seat| seat == current)
            }
            BettingPhase::Complete(_) => false,
        }
    }
}

pub(in crate::engine::nlhe) fn progress(
    hand: &mut HandState,
    mut players: Vec<HandPlayer>,
    mut round: BettingRound,
) -> Result<(), BettingError> {
    let after = match round.phase {
        BettingPhase::Acting(seat) => seat,
        BettingPhase::Complete(_) => return Err(BettingError::BettingComplete),
    };
    let mut live = players.iter().filter(|player| player.is_live());
    let first = live.next().ok_or(BettingError::UnknownPlayer)?;
    if live.next().is_none() {
        round.phase =
            BettingPhase::Complete(BettingEnd::Uncontested(first.participant.player_id()));
    } else if let Some(next) = round.next_actor(&players, after) {
        round.phase = BettingPhase::Acting(next);
    } else {
        let active_count = players.iter().filter(|player| player.can_act()).count();
        let advanced = if active_count < 2 {
            hand.deal.runout()?
        } else {
            hand.deal.advance_street()?
        };
        if advanced {
            for player in &mut players {
                player.street_committed = ChipAmount::ZERO;
                player.last_acted_wager = None;
            }
            round.wager = ChipAmount::ZERO;
            round.full_increment = round.big_blind;
        }
        round.phase = if active_count < 2 || !advanced {
            BettingPhase::Complete(BettingEnd::Showdown)
        } else {
            let first = hand.positions.postflop_first();
            let next = round
                .required_actors(&players)
                .min_by_key(|seat| (*seat < first, *seat))
                .ok_or(BettingError::UnknownPlayer)?;
            BettingPhase::Acting(next)
        };
    }
    hand.players = players;
    hand.betting = round;
    Ok(())
}

impl HandPlayer {
    pub(in crate::engine::nlhe) const fn can_act(&self) -> bool {
        match self.status {
            PlayerStatus::Active => true,
            PlayerStatus::Folded | PlayerStatus::AllIn => false,
        }
    }

    pub(in crate::engine::nlhe) const fn is_live(&self) -> bool {
        match self.status {
            PlayerStatus::Active | PlayerStatus::AllIn => true,
            PlayerStatus::Folded => false,
        }
    }
}
