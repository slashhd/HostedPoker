//! Pure allowlist projection. Room authorization, storage health and clocks stay outside.

mod result;
mod types;
pub use result::{CommittedResult, PlayerResult};
pub use types::{BlindSeats, PlayerView, PublicSeat, SeatStatus, ShowdownReveal, ViewPhase};

use super::{
    betting::{BettingEnd, BettingError, BettingPhase},
    pots::{ContributionLayer, Pot, contribution_layers},
    state::{HandPlayer, HandState, NlheState},
};
use crate::engine::{
    chips::{ChipError, Inventory},
    ids::PlayerId,
    money::MoneyError,
    types::PlayerStatus,
};

impl NlheState {
    /// Card-free progression shared by recipient views and public discovery.
    #[must_use]
    pub const fn public_phase(&self) -> ViewPhase {
        let Some(hand) = self.hand.as_ref() else {
            return ViewPhase::Waiting;
        };
        match hand.betting().phase() {
            BettingPhase::Acting(_) => ViewPhase::Playing(hand.deal().street()),
            BettingPhase::Complete(_) => {
                if self.committed_outcome().is_some() {
                    ViewPhase::ResultDisplay
                } else {
                    ViewPhase::Settling
                }
            }
        }
    }

    /// Builds a fresh allowlisted view for an independently authorized room recipient.
    /// Undealt recipients get public facts, but no cards or actions. Does not authorize access.
    /// # Errors
    /// Returns checked internal arithmetic/legality errors; transport must sanitize them.
    pub fn project_for(&self, recipient: PlayerId) -> Result<PlayerView, BettingError> {
        let mut view = PlayerView {
            recipient,
            hand_id: None,
            blinds: None,
            phase: self.public_phase(),
            seats: self
                .seats
                .iter()
                .enumerate()
                .filter_map(|(index, player)| {
                    player.as_ref().map(|player| {
                        let seat = super::seating::SeatIndex::new(index)
                            .map_err(|_| BettingError::UnknownPlayer)?;
                        Ok(PublicSeat::from((seat, player)))
                    })
                })
                .collect::<Result<_, BettingError>>()?,
            board: Vec::new(),
            pots: Vec::new(),
            pot_inventory: None,
            own_cards: Vec::new(),
            legal_actions: None,
            actor: None,
            showdown_reveals: Vec::new(),
            last_result: self.last_result.clone(),
        };
        let Some(hand) = &self.hand else {
            return Ok(view);
        };
        view.hand_id = Some(hand.snapshot().hand_id());
        view.blinds = Some(BlindSeats {
            small: hand.positions().small_blind(),
            big: hand.positions().big_blind(),
        });
        view.board = hand.deal().board().to_vec();
        view.pots = contested_pots(hand)?;
        if self.committed_outcome().is_none() {
            view.pot_inventory = held_chips(hand)?;
        }
        let reveal = match hand.betting().phase() {
            BettingPhase::Acting(seat) => {
                let actor = hand
                    .players()
                    .iter()
                    .find(|player| player.seat() == seat)
                    .ok_or(BettingError::UnknownPlayer)?
                    .participant()
                    .player_id();
                view.actor = Some(actor);
                if recipient == actor {
                    view.legal_actions = Some(self.legal_actions(recipient)?);
                }
                false
            }
            BettingPhase::Complete(end) => match end {
                BettingEnd::Uncontested(_) => false,
                BettingEnd::Showdown => hand.deal().board().len() == 5,
            },
        };
        for player in hand.players() {
            let principal = player.participant().player_id();
            let destination = view
                .seats
                .iter_mut()
                .find(|seat| seat.seat == player.seat() && seat.player_id == principal);
            if let Some(seat) = destination.filter(|_| self.committed_outcome().is_none()) {
                seat.stack = player.stack();
                seat.inventory = player.inventory().cloned();
                seat.street_commitment = player.street_committed();
                seat.hand_commitment = player.committed();
                seat.status = match player.status() {
                    PlayerStatus::Active => SeatStatus::Active,
                    PlayerStatus::Folded => SeatStatus::Folded,
                    PlayerStatus::AllIn => SeatStatus::AllIn,
                };
            }
            let cards = hand
                .deal()
                .hole_cards(player.seat())
                .ok_or(BettingError::UnknownPlayer)?;
            if principal == recipient {
                view.own_cards.extend_from_slice(cards);
            }
            let live = match player.status() {
                PlayerStatus::Active | PlayerStatus::AllIn => true,
                PlayerStatus::Folded => false,
            };
            if reveal && live {
                view.showdown_reveals.push(ShowdownReveal {
                    player_id: principal,
                    cards: *cards,
                });
            }
        }
        Ok(view)
    }
}

fn contested_pots(hand: &HandState) -> Result<Vec<Pot>, MoneyError> {
    Ok(contribution_layers(hand)?
        .into_iter()
        .filter_map(|layer| match layer {
            ContributionLayer::Pot(pot) => Some(pot),
            ContributionLayer::Refund { .. } => None,
        })
        .collect())
}

fn held_chips(hand: &HandState) -> Result<Option<Inventory>, ChipError> {
    let mut contributions = hand
        .players()
        .iter()
        .filter_map(HandPlayer::contribution_inventory);
    let Some(first) = contributions.next() else {
        return Ok(None);
    };
    contributions
        .try_fold(first.clone(), |total, paid| total.merge(paid))
        .map(Some)
}
