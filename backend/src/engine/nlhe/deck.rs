//! Private consuming deck, freshly OS-seeded for each hand.

use std::fmt;

use rand::{SeedableRng, TryCryptoRng, rngs::OsRng, seq::SliceRandom};
use rand_chacha::ChaCha20Rng;

use crate::engine::cards::{Card, STANDARD_CARDS};

/// A failed deck operation, without private cards or entropy details.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DeckError {
    /// Secure entropy could not be obtained; the hand must not start.
    #[error("secure deck entropy unavailable")]
    EntropyUnavailable,
    /// Too few cards remain for the entire operation, including its burn.
    #[error("deck exhausted: requested {requested}, remaining {remaining}")]
    Exhausted {
        /// Total cards required, including burns.
        requested: usize,
        /// Cards still available before the rejected operation.
        remaining: usize,
    },
}

/// A 52-card shuffled deck; neither its order nor burns are inspectable.
pub struct Deck {
    cards: [Card; 52],
    cursor: usize,
}

impl fmt::Debug for Deck {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Deck").finish_non_exhaustive()
    }
}

impl Deck {
    pub(super) const fn transaction_copy(&self) -> Self {
        Self {
            cards: self.cards,
            cursor: self.cursor,
        }
    }

    /// Constructs a fresh cryptographically shuffled deck using fallible OS entropy.
    /// # Errors
    /// Returns [`DeckError::EntropyUnavailable`] rather than falling back or panicking.
    pub fn shuffled() -> Result<Self, DeckError> {
        Self::with_entropy(&mut OsRng)
    }

    /// Constructor seam for trusted entropy adapters and deterministic test fixtures.
    /// Production callers should use [`Self::shuffled`], not expose entropy configuration.
    /// # Errors
    /// Returns [`DeckError::EntropyUnavailable`] when seeding fails, even partially.
    pub fn with_entropy(entropy: &mut impl TryCryptoRng) -> Result<Self, DeckError> {
        let mut rng =
            ChaCha20Rng::try_from_rng(entropy).map_err(|_| DeckError::EntropyUnavailable)?;
        let mut cards = STANDARD_CARDS;
        cards.shuffle(&mut rng);
        Ok(Self { cards, cursor: 0 })
    }

    /// Replaces the deck for a new hand only after secure construction succeeds.
    /// # Errors
    /// Returns [`DeckError::EntropyUnavailable`] with the old deck unchanged.
    pub fn reshuffle(&mut self) -> Result<(), DeckError> {
        self.reshuffle_with_entropy(&mut OsRng)
    }

    /// Trusted fixture seam for transactional new-hand entropy tests.
    /// # Errors
    /// Returns [`DeckError::EntropyUnavailable`] with the old deck unchanged.
    pub fn reshuffle_with_entropy(
        &mut self,
        entropy: &mut impl TryCryptoRng,
    ) -> Result<(), DeckError> {
        *self = Self::with_entropy(entropy)?;
        Ok(())
    }

    /// Number of cards not yet drawn or burned.
    #[must_use]
    pub const fn remaining(&self) -> usize {
        self.cards.len() - self.cursor
    }

    /// Consumes the next card.
    /// # Errors
    /// Returns [`DeckError::Exhausted`] without mutation when empty.
    pub fn draw(&mut self) -> Result<Card, DeckError> {
        let [card] = self.take::<1>(0)?;
        Ok(card)
    }

    /// Discards one card without exposing it.
    /// # Errors
    /// Returns [`DeckError::Exhausted`] without mutation when empty.
    pub fn burn(&mut self) -> Result<(), DeckError> {
        self.draw().map(|_| ())
    }

    /// Burns one card and consumes the three-card flop atomically.
    /// # Errors
    /// Returns [`DeckError::Exhausted`] without mutation when fewer than four cards remain.
    pub fn flop(&mut self) -> Result<[Card; 3], DeckError> {
        self.take::<3>(1)
    }

    /// Burns one card and consumes the turn atomically.
    /// # Errors
    /// Returns [`DeckError::Exhausted`] without mutation when fewer than two cards remain.
    pub fn turn(&mut self) -> Result<Card, DeckError> {
        let [card] = self.take::<1>(1)?;
        Ok(card)
    }

    /// Burns one card and consumes the river atomically.
    /// # Errors
    /// Returns [`DeckError::Exhausted`] without mutation when fewer than two cards remain.
    pub fn river(&mut self) -> Result<Card, DeckError> {
        let [card] = self.take::<1>(1)?;
        Ok(card)
    }

    fn take<const N: usize>(&mut self, burns: usize) -> Result<[Card; N], DeckError> {
        let start = self.cursor + burns;
        let cards = self
            .cards
            .get(start..)
            .and_then(<[Card]>::first_chunk::<N>)
            .copied()
            .ok_or_else(|| DeckError::Exhausted {
                requested: N + burns,
                remaining: self.remaining(),
            })?;
        self.cursor = start + N;
        Ok(cards)
    }
}
