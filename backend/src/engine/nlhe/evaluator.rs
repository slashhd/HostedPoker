//! Allocation-free poker values; suits establish flushes but never break ties.

pub use crate::engine::cards::{Card, CardError as EvaluationError, Rank, Suit};

const _: () = assert!(crate::engine::cards::STANDARD_CARDS.len() <= 64);

/// The complete category order, weakest first; a royal is a straight flush.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Category {
    /// Five unrelated ranks.
    HighCard,
    /// One pair.
    Pair,
    /// Two pairs.
    TwoPair,
    /// Three equal ranks.
    ThreeOfAKind,
    /// Five consecutive ranks, including ace-low.
    Straight,
    /// Five cards of one suit.
    Flush,
    /// Three equal ranks and a pair.
    FullHouse,
    /// Four equal ranks.
    FourOfAKind,
    /// A straight of one suit.
    StraightFlush,
}

impl Category {
    const fn code(self) -> u32 {
        match self {
            Self::HighCard => 0,
            Self::Pair => 1,
            Self::TwoPair => 2,
            Self::ThreeOfAKind => 3,
            Self::Straight => 4,
            Self::Flush => 5,
            Self::FullHouse => 6,
            Self::FourOfAKind => 7,
            Self::StraightFlush => 8,
        }
    }
}

/// Exact poker order: category followed by five descending-priority rank nibbles.
/// Unused kickers are zero; no suit participates in equality or ordering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HandRank {
    category: Category,
    packed: u32,
}

impl HandRank {
    fn new(category: Category, kickers: [u8; 5]) -> Self {
        let packed = kickers.into_iter().fold(category.code(), |score, rank| {
            (score << 4) | u32::from(rank)
        });
        Self { category, packed }
    }
    /// Hand category.
    #[must_use]
    pub const fn category(self) -> Category {
        self.category
    }
    /// Rank-only tiebreakers, in comparison priority, padded with zero.
    #[must_use]
    pub const fn kickers(self) -> [u8; 5] {
        let [low, middle, high, _] = self.packed.to_le_bytes();
        [high & 15, middle >> 4, middle & 15, low >> 4, low & 15]
    }
    /// Category in bits 20..=23, followed by five four-bit tiebreakers.
    #[must_use]
    pub const fn packed(self) -> u32 {
        self.packed
    }
}

fn unique(cards: &[Card]) -> Result<(), EvaluationError> {
    let mut seen = 0_u64;
    for card in cards {
        let bit = 1_u64 << (card.suit().value() * 13 + card.rank().value() - 2);
        if seen & bit != 0 {
            return Err(EvaluationError::DuplicateCard);
        }
        seen |= bit;
    }
    Ok(())
}

fn ordered(masks: &[u16]) -> [u8; 5] {
    let mut output = [0; 5];
    let mut slots = output.iter_mut();
    for mask in masks {
        for rank in (2..=14).rev() {
            if mask & (1 << (rank - 2)) != 0
                && let Some(slot) = slots.next()
            {
                *slot = rank;
            }
        }
    }
    output
}

fn five(cards: &[Card; 5]) -> HandRank {
    let mut suits = [0_u16; 4];
    for card in cards {
        for (index, mask) in suits.iter_mut().enumerate() {
            if index == usize::from(card.suit().value()) {
                *mask |= 1 << (card.rank().value() - 2);
            }
        }
    }
    let [clubs, diamonds, hearts, spades] = suits;
    let all = clubs | diamonds | hearts | spades;
    let repeated = (clubs & diamonds)
        | (clubs & hearts)
        | (clubs & spades)
        | (diamonds & hearts)
        | (diamonds & spades)
        | (hearts & spades);
    let triples = (clubs & diamonds & hearts)
        | (clubs & diamonds & spades)
        | (clubs & hearts & spades)
        | (diamonds & hearts & spades);
    let quads = clubs & diamonds & hearts & spades;
    let pairs = repeated & !triples;
    let singles = all & !repeated;
    let flush = suits.into_iter().any(|mask| mask.count_ones() == 5);
    let straight = (6..=14)
        .rev()
        .find(|high| all == (31 << (high - 6)))
        .unwrap_or(if all == 0x100f { 5 } else { 0 });
    let (category, kickers) = match (
        flush,
        straight,
        quads != 0,
        triples != 0,
        pairs.count_ones(),
    ) {
        (true, high, _, _, _) if high > 0 => (Category::StraightFlush, [high, 0, 0, 0, 0]),
        (_, _, true, _, _) => (Category::FourOfAKind, ordered(&[quads, singles])),
        (_, _, _, true, 1) => (Category::FullHouse, ordered(&[triples, pairs])),
        (true, _, _, _, _) => (Category::Flush, ordered(&[all])),
        (_, high, _, _, _) if high > 0 => (Category::Straight, [high, 0, 0, 0, 0]),
        (_, _, _, true, _) => (Category::ThreeOfAKind, ordered(&[triples, singles])),
        (_, _, _, _, 2) => (Category::TwoPair, ordered(&[pairs, singles])),
        (_, _, _, _, 1) => (Category::Pair, ordered(&[pairs, singles])),
        _ => (Category::HighCard, ordered(&[all])),
    };
    HandRank::new(category, kickers)
}

/// Evaluates exactly five valid, distinct cards.
/// # Errors
/// Returns `DuplicateCard` if a physical card is repeated.
pub fn evaluate_five(cards: &[Card; 5]) -> Result<HandRank, EvaluationError> {
    unique(cards)?;
    Ok(five(cards))
}

/// Evaluates all 21 five-card subsets of seven valid, distinct cards.
/// # Errors
/// Returns `DuplicateCard` before evaluating if a physical card is repeated.
pub fn evaluate_seven(cards: &[Card; 7]) -> Result<HandRank, EvaluationError> {
    unique(cards)?;
    let mut best = HandRank::new(Category::HighCard, [0; 5]);
    let [first, ..] = cards;
    for omit_first in 0..7 {
        for omit_second in omit_first + 1..7 {
            let mut selected = [*first; 5];
            let included = cards
                .iter()
                .enumerate()
                .filter(|(index, _)| *index != omit_first && *index != omit_second)
                .map(|(_, card)| *card);
            for (slot, card) in selected.iter_mut().zip(included) {
                *slot = card;
            }
            best = best.max(five(&selected));
        }
    }
    Ok(best)
}

#[cfg(test)]
mod tests {
    use super::{Card, Category, EvaluationError, Rank, Suit, evaluate_five};

    #[test]
    fn wheel_ranks_below_six_high_when_aces_are_low() -> Result<(), EvaluationError> {
        let suit = Suit::new(0)?;
        let wheel = [14, 2, 3, 4, 5].map(|rank| Rank::new(rank).map(|rank| Card::new(rank, suit)));
        let six_high =
            [2, 3, 4, 5, 6].map(|rank| Rank::new(rank).map(|rank| Card::new(rank, suit)));
        let [ace, two, three, four, five] = wheel;
        let [low, next, middle, high, six] = six_high;

        let wheel = evaluate_five(&[ace?, two?, three?, four?, five?])?;
        let six_high = evaluate_five(&[low?, next?, middle?, high?, six?])?;

        assert_eq!(wheel.category(), Category::StraightFlush);
        assert_eq!(wheel.kickers(), [5, 0, 0, 0, 0]);
        assert_eq!(wheel.packed(), 0x85_0000);
        assert!(wheel < six_high);
        Ok(())
    }
}
