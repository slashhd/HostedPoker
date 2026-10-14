use super::*;
use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;
use std::collections::HashSet;

#[test]
fn two_rounds_and_three_street_burns_match_consuming_deck() -> Result<(), Box<dyn std::error::Error>>
{
    for count in 2..=10 {
        let mut entropy = ChaCha20Rng::from_seed([23; 32]);
        let mut reference_entropy = ChaCha20Rng::from_seed([23; 32]);
        let order = (0..count)
            .rev()
            .map(SeatIndex::new)
            .collect::<Result<Vec<_>, _>>()?;
        let mut reference = Deck::with_entropy(&mut reference_entropy)?;
        let first = (0..count)
            .map(|_| reference.draw())
            .collect::<Result<Vec<_>, _>>()?;
        let second = (0..count)
            .map(|_| reference.draw())
            .collect::<Result<Vec<_>, _>>()?;

        let mut deal = Deal::new(Deck::with_entropy(&mut entropy)?, &order)?;

        let mut seen = HashSet::new();
        for ((seat, first), second) in order.iter().zip(first).zip(second) {
            let cards = deal.hole_cards(*seat).ok_or("missing cards")?;
            assert_eq!(*cards, [first, second]);
            seen.extend(cards.iter().copied());
        }
        assert_eq!(seen.len(), count * 2);
        assert_eq!(deal.street(), Street::Preflop);
        assert_eq!(deal.board(), []);
        let flop = reference.flop()?;
        assert!(deal.advance_street()?);
        assert_eq!(deal.board(), flop);
        let turn = reference.turn()?;
        assert!(deal.advance_street()?);
        assert_eq!(deal.board().last(), Some(&turn));
        let river = reference.river()?;
        assert!(deal.advance_street()?);
        let [first, second, third] = flop;
        assert_eq!(deal.board(), [first, second, third, turn, river]);
        assert!(!deal.advance_street()?);
        assert_eq!(deal.street(), Street::River);
        assert_eq!(deal.remaining(), 52 - count * 2 - 8);
        seen.extend(deal.board().iter().copied());
        assert_eq!(seen.len(), count * 2 + 5);
        assert_eq!(format!("{deal:?}"), "Deal { street: River, .. }");
    }
    Ok(())
}
