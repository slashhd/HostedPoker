//! Card boundaries, secure entropy failure and consuming deal semantics.

use std::collections::HashSet;

use openholdem_backend::engine::nlhe::deck::{Deck, DeckError};
use rand::{SeedableRng, TryCryptoRng, TryRngCore};
use rand_chacha::ChaCha20Rng;

struct FailedEntropy;

impl TryRngCore for FailedEntropy {
    type Error = std::io::Error;

    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        Err(std::io::Error::other("fixture entropy unavailable"))
    }

    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        Err(std::io::Error::other("fixture entropy unavailable"))
    }

    fn try_fill_bytes(&mut self, destination: &mut [u8]) -> Result<(), Self::Error> {
        destination.iter_mut().take(4).for_each(|byte| *byte = 17);
        Err(std::io::Error::other("fixture entropy unavailable"))
    }
}

impl TryCryptoRng for FailedEntropy {}

#[test]
fn seeded_test_decks_have_unique_cards_and_correct_burns() -> Result<(), DeckError> {
    let mut entropy = ChaCha20Rng::from_seed([41; 32]);
    let mut reference_entropy = ChaCha20Rng::from_seed([41; 32]);
    let mut deck = Deck::with_entropy(&mut entropy)?;
    let mut reference = Deck::with_entropy(&mut reference_entropy)?;
    let expected = (0..52)
        .map(|_| reference.draw())
        .collect::<Result<Vec<_>, _>>()?;

    let hole_cards = [deck.draw()?, deck.draw()?];
    let flop = deck.flop()?;
    let turn = deck.turn()?;
    let river = deck.river()?;

    assert_eq!(Some(hole_cards.as_slice()), expected.get(..2));
    assert_eq!(Some(flop.as_slice()), expected.get(3..6));
    assert_eq!(Some(&turn), expected.get(7));
    assert_eq!(Some(&river), expected.get(9));
    assert_eq!(deck.remaining(), 42);
    assert_eq!(expected.iter().copied().collect::<HashSet<_>>().len(), 52);
    assert!(
        expected
            .iter()
            .all(|card| (2..=14).contains(&card.rank().value())
                && (0..=3).contains(&card.suit().value()))
    );
    for expected_card in expected.iter().skip(10) {
        assert_eq!(deck.draw()?, *expected_card);
    }
    assert_eq!(
        deck.draw(),
        Err(DeckError::Exhausted {
            requested: 1,
            remaining: 0
        })
    );
    Ok(())
}

#[test]
fn entropy_failure_refuses_hand_without_mutation() -> Result<(), DeckError> {
    let mut entropy = ChaCha20Rng::from_seed([73; 32]);
    let mut reference_entropy = ChaCha20Rng::from_seed([73; 32]);
    let mut deck = Deck::with_entropy(&mut entropy)?;
    let mut reference = Deck::with_entropy(&mut reference_entropy)?;
    assert_eq!(deck.draw()?, reference.draw()?);
    assert_eq!(deck.flop()?, reference.flop()?);
    let remaining = deck.remaining();

    let result = deck.reshuffle_with_entropy(&mut FailedEntropy);

    assert_eq!(result, Err(DeckError::EntropyUnavailable));
    assert_eq!(deck.remaining(), remaining);
    for _ in 0..remaining {
        assert_eq!(deck.draw()?, reference.draw()?);
    }
    assert!(matches!(
        Deck::with_entropy(&mut FailedEntropy),
        Err(DeckError::EntropyUnavailable)
    ));
    Ok(())
}

#[test]
fn street_deals_reject_exhaustion_without_consuming_cards() -> Result<(), DeckError> {
    type StreetDeal = fn(&mut Deck) -> Result<(), DeckError>;
    let operations: [StreetDeal; 3] = [
        |deck| deck.flop().map(|_| ()),
        |deck| deck.turn().map(|_| ()),
        |deck| deck.river().map(|_| ()),
    ];
    for (operation, required) in operations.into_iter().zip([4, 2, 2]) {
        for remaining in 0..required {
            let mut entropy = ChaCha20Rng::from_seed([19; 32]);
            let mut reference_entropy = ChaCha20Rng::from_seed([19; 32]);
            let mut deck = Deck::with_entropy(&mut entropy)?;
            let mut reference = Deck::with_entropy(&mut reference_entropy)?;
            for _ in remaining..52 {
                assert_eq!(deck.draw()?, reference.draw()?);
            }

            let result = operation(&mut deck);

            assert_eq!(
                result,
                Err(DeckError::Exhausted {
                    requested: required,
                    remaining
                })
            );
            assert_eq!(deck.remaining(), remaining);
            for _ in 0..remaining {
                assert_eq!(deck.draw()?, reference.draw()?);
            }
        }
    }
    Ok(())
}

#[test]
fn burn_consumes_one_card_and_rejects_an_empty_deck() -> Result<(), DeckError> {
    let mut entropy = ChaCha20Rng::from_seed([5; 32]);
    let mut deck = Deck::with_entropy(&mut entropy)?;

    for _ in 0..52 {
        deck.burn()?;
    }

    assert_eq!(deck.remaining(), 0);
    assert_eq!(
        deck.burn(),
        Err(DeckError::Exhausted {
            requested: 1,
            remaining: 0
        })
    );
    Ok(())
}

proptest::proptest! {
    #[test]
    fn every_seed_preserves_all_physical_cards(seed in proptest::array::uniform32(proptest::prelude::any::<u8>())) {
        let mut entropy = ChaCha20Rng::from_seed(seed);
        let mut deck = Deck::with_entropy(&mut entropy).map_err(|error| proptest::test_runner::TestCaseError::fail(error.to_string()))?;

        let cards = (0..52).map(|_| deck.draw()).collect::<Result<HashSet<_>, _>>().map_err(|error| proptest::test_runner::TestCaseError::fail(error.to_string()))?;

        proptest::prop_assert_eq!(cards.len(), 52);
        proptest::prop_assert_eq!(deck.remaining(), 0);
    }
}

#[test]
fn different_entropy_changes_the_dealt_order() -> Result<(), DeckError> {
    let mut first_entropy = ChaCha20Rng::from_seed([11; 32]);
    let mut second_entropy = ChaCha20Rng::from_seed([12; 32]);
    let mut first = Deck::with_entropy(&mut first_entropy)?;
    let mut second = Deck::with_entropy(&mut second_entropy)?;

    let first_order = (0..52)
        .map(|_| first.draw())
        .collect::<Result<Vec<_>, _>>()?;
    let second_order = (0..52)
        .map(|_| second.draw())
        .collect::<Result<Vec<_>, _>>()?;

    assert_ne!(first_order, second_order);
    Ok(())
}

#[test]
fn successful_reshuffle_replaces_consumed_deck_with_a_fresh_fixture() -> Result<(), DeckError> {
    let mut old_entropy = ChaCha20Rng::from_seed([20; 32]);
    let mut new_entropy = ChaCha20Rng::from_seed([21; 32]);
    let mut reference_entropy = ChaCha20Rng::from_seed([21; 32]);
    let mut deck = Deck::with_entropy(&mut old_entropy)?;
    let mut reference = Deck::with_entropy(&mut reference_entropy)?;
    deck.burn()?;
    deck.flop()?;

    deck.reshuffle_with_entropy(&mut new_entropy)?;

    assert_eq!(deck.remaining(), 52);
    for _ in 0..52 {
        assert_eq!(deck.draw()?, reference.draw()?);
    }
    Ok(())
}
