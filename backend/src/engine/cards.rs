//! Valid physical card values shared by dealing and evaluation.

/// Invalid card input at the engine boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CardError {
    /// Rank is outside two through ace.
    #[error("invalid card rank {0}")]
    InvalidRank(u8),
    /// Suit is outside the four identifiers.
    #[error("invalid card suit {0}")]
    InvalidSuit(u8),
    /// The same physical card occurs more than once.
    #[error("duplicate card")]
    DuplicateCard,
}

/// A checked rank from two (2) through ace (14).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rank(u8);

impl Rank {
    /// Parses a numeric rank, with ace high.
    /// # Errors
    /// Returns [`CardError::InvalidRank`] outside 2..=14.
    pub const fn new(value: u8) -> Result<Self, CardError> {
        match value {
            2..=14 => Ok(Self(value)),
            _ => Err(CardError::InvalidRank(value)),
        }
    }

    /// Numeric rank, with ace high.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }
}

/// One of four suit identifiers, without poker ordering significance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Suit(u8);

impl Suit {
    /// Parses a suit identifier.
    /// # Errors
    /// Returns [`CardError::InvalidSuit`] outside 0..=3.
    pub const fn new(value: u8) -> Result<Self, CardError> {
        match value {
            0..=3 => Ok(Self(value)),
            _ => Err(CardError::InvalidSuit(value)),
        }
    }

    /// Suit identifier; it is not a kicker.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }
}

/// A valid physical card, independent of dealing and entropy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Card {
    rank: Rank,
    suit: Suit,
}

impl Card {
    /// Combines already checked rank and suit values.
    #[must_use]
    pub const fn new(rank: Rank, suit: Suit) -> Self {
        Self { rank, suit }
    }

    /// Card rank.
    #[must_use]
    pub const fn rank(self) -> Rank {
        self.rank
    }

    /// Card suit.
    #[must_use]
    pub const fn suit(self) -> Suit {
        self.suit
    }
}

#[expect(
    clippy::indexing_slicing,
    reason = "constant evaluation proves all 52 indices in bounds"
)]
pub(crate) const STANDARD_CARDS: [Card; 52] = {
    let mut cards = [Card::new(Rank(2), Suit(0)); 52];
    let mut index = 0;
    let mut suit = 0;
    while suit < 4 {
        let mut rank = 2;
        while rank <= 14 {
            cards[index] = Card::new(Rank(rank), Suit(suit));
            index += 1;
            rank += 1;
        }
        suit += 1;
    }
    cards
};

#[cfg(test)]
mod tests {
    use super::{Card, CardError, Rank, Suit};

    #[test]
    fn card_constructors_reject_every_invalid_byte() -> Result<(), CardError> {
        for value in 0..=u8::MAX {
            let rank = Rank::new(value);
            let suit = Suit::new(value);

            match value {
                2..=14 => assert_eq!(rank?.value(), value),
                _ => assert_eq!(rank, Err(CardError::InvalidRank(value))),
            }
            match value {
                0..=3 => assert_eq!(suit?.value(), value),
                _ => assert_eq!(suit, Err(CardError::InvalidSuit(value))),
            }
        }
        let card = Card::new(Rank::new(14)?, Suit::new(3)?);
        assert_eq!((card.rank().value(), card.suit().value()), (14, 3));
        Ok(())
    }
}
