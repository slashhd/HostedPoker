//! Trusted consuming deal primitives, separate from legal betting progression.

use super::{
    deck::{Deck, DeckError},
    seating::SeatIndex,
};
use crate::engine::{cards::Card, types::Street};
use std::{collections::BTreeMap, fmt};

/// Private hole cards, consuming deck and public board. Debug never prints cards.
pub struct Deal {
    deck: Deck,
    holes: BTreeMap<SeatIndex, [Card; 2]>,
    board: Vec<Card>,
    street: Street,
}

impl fmt::Debug for Deal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Deal")
            .field("street", &self.street)
            .finish_non_exhaustive()
    }
}

impl Deal {
    pub(super) fn transaction_copy(&self) -> Self {
        Self {
            deck: self.deck.transaction_copy(),
            holes: self.holes.clone(),
            board: self.board.clone(),
            street: self.street,
        }
    }

    /// Deals two complete clockwise rounds in the supplied position order.
    /// The owning hand validates the distinct 2..10 seats before calling this.
    /// # Errors
    /// Returns a typed deck error if there are insufficient cards.
    pub(super) fn new(mut deck: Deck, order: &[SeatIndex]) -> Result<Self, DeckError> {
        let first = order
            .iter()
            .map(|seat| Ok((*seat, deck.draw()?)))
            .collect::<Result<Vec<_>, DeckError>>()?;
        let holes = first
            .into_iter()
            .map(|(seat, card)| Ok((seat, [card, deck.draw()?])))
            .collect::<Result<BTreeMap<_, _>, DeckError>>()?;
        Ok(Self {
            deck,
            holes,
            board: Vec::with_capacity(5),
            street: Street::Preflop,
        })
    }

    /// Server-internal private lookup, not a recipient projection or authorization.
    #[must_use]
    pub fn hole_cards(&self, seat: SeatIndex) -> Option<&[Card; 2]> {
        self.holes.get(&seat)
    }
    /// Community cards already dealt, excluding burns.
    #[must_use]
    pub fn board(&self) -> &[Card] {
        &self.board
    }
    /// Current street of the board.
    #[must_use]
    pub const fn street(&self) -> Street {
        self.street
    }
    /// Undrawn and unburned cards, without exposing order.
    #[must_use]
    pub const fn remaining(&self) -> usize {
        self.deck.remaining()
    }

    /// Trusted street-dealing primitive, called by betting only after a round ends.
    /// Returns false at river without drawing; each earlier transition burns once.
    /// # Errors
    /// Propagates deck exhaustion without altering board or street.
    pub fn advance_street(&mut self) -> Result<bool, DeckError> {
        let next = match self.street {
            Street::Preflop => {
                self.board.extend(self.deck.flop()?);
                Street::Flop
            }
            Street::Flop => {
                self.board.push(self.deck.turn()?);
                Street::Turn
            }
            Street::Turn => {
                self.board.push(self.deck.river()?);
                Street::River
            }
            Street::River => return Ok(false),
        };
        self.street = next;
        Ok(true)
    }

    pub(super) fn runout(&mut self) -> Result<bool, DeckError> {
        let requested = match self.street {
            Street::Preflop => 8,
            Street::Flop => 4,
            Street::Turn => 2,
            Street::River => return Ok(false),
        };
        if self.deck.remaining() < requested {
            return Err(DeckError::Exhausted {
                requested,
                remaining: self.deck.remaining(),
            });
        }
        while self.advance_street()? {}
        Ok(true)
    }
}

#[cfg(test)]
#[path = "deal_tests.rs"]
mod tests;
