use super::fixtures::*;
use openholdem_backend::engine::{
    chips::{BuyInBounds, ChipConfig, CirculatingCap},
    nlhe::{deck::DeckError, state::StartError},
    participants::Participant,
};
use rand::{TryCryptoRng, TryRngCore};

struct PartialEntropy;

impl TryRngCore for PartialEntropy {
    type Error = std::io::Error;
    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        Err(std::io::Error::other("fixture entropy"))
    }
    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        Err(std::io::Error::other("fixture entropy"))
    }
    fn try_fill_bytes(&mut self, bytes: &mut [u8]) -> Result<(), Self::Error> {
        bytes.iter_mut().take(7).for_each(|byte| *byte = 13);
        Err(std::io::Error::other("fixture partial entropy"))
    }
}
impl TryCryptoRng for PartialEntropy {}

#[test]
fn partial_entropy_failure_preserves_roster_blinds_and_first_button() -> TestResult {
    let mut table = table(6)?;
    table.set_seat(seat(1)?, Some(player(1, 7)?))?;
    table.set_seat(seat(4)?, Some(player(4, 100)?))?;
    let before = table.seats().to_vec();

    let result =
        table.start_hand_with_entropy(HandPreparation::new(hand(1), &[]), &mut PartialEntropy);

    assert_eq!(result, Err(StartError::Deck(DeckError::EntropyUnavailable)));
    assert!(table.hand().is_none());
    assert_eq!(table.seats(), before);
    table.start_hand_with_entropy(HandPreparation::new(hand(1), &[]), &mut entropy())?;
    let hand = table.hand().ok_or("missing hand")?;
    assert_eq!(hand.positions().button(), seat(1)?);
    assert_eq!(hand.player(seat(1)?)?.committed(), amount(7)?);
    assert_eq!(hand.player(seat(4)?)?.stack(), amount(80)?);
    Ok(())
}

#[test]
fn eligibility_skips_waiting_sitout_zero_and_vacancies_without_compaction() -> TestResult {
    let mut table = table(10)?;
    for (index, value) in [(0, 100), (2, 100), (4, 0), (7, 100), (9, 100)] {
        table.set_seat(seat(index)?, Some(player(index, value)?))?;
    }
    table.set_availability(seat(0)?, Availability::Waiting)?;
    table.set_availability(seat(2)?, Availability::SittingOut)?;

    table.start_hand_with_entropy(HandPreparation::new(hand(1), &[]), &mut entropy())?;

    let current = table.hand().ok_or("missing hand")?;
    assert_eq!(
        current
            .players()
            .iter()
            .map(|player| player.seat().value())
            .collect::<Vec<_>>(),
        [7, 9]
    );
    assert_eq!(current.positions().button(), seat(7)?);
    assert_eq!(current.positions().big_blind(), seat(9)?);
    assert_eq!(table.seats().len(), 10);
    Ok(())
}

#[test]
fn duplicate_principals_accounts_and_out_of_range_rosters_are_atomic() -> TestResult {
    let mut table = table(2)?;
    let original = player(0, 100)?;
    table.set_seat(seat(0)?, Some(original.clone()))?;
    let before = table.seats().to_vec();
    let other = player(1, 100)?.participant();
    let duplicate_account = openholdem_backend::engine::nlhe::seating::SeatedPlayer::new(
        Participant::new(
            other.player_id(),
            original.participant().user_id(),
            amount(100)?,
        ),
        None,
        Availability::Ready,
    )?;

    let results = [
        table.set_seat(seat(1)?, Some(original)),
        table.set_seat(seat(1)?, Some(duplicate_account)),
        table.set_seat(seat(2)?, Some(player(2, 100)?)),
    ];

    assert!(results.iter().all(Result::is_err));
    assert_eq!(table.seats(), before);
    assert!(table.hand().is_none());
    Ok(())
}

#[test]
fn invalid_settings_never_replace_the_ready_table() -> TestResult {
    let mut table = table(2)?;
    table.set_seat(seat(0)?, Some(player(0, 100)?))?;
    table.set_seat(seat(1)?, Some(player(1, 100)?))?;
    let before = table.seats().to_vec();

    for (small, big) in [(0, 20), (20, 20), (30, 20), (10, 200)] {
        let result = ChipConfig::automatic(
            BuyInBounds {
                small_blind: amount(small)?,
                big_blind: amount(big)?,
                minimum: amount(100)?,
                starting: amount(100)?,
                maximum: amount(100)?,
            },
            CirculatingCap::new(1_000_000)?,
        );
        assert!(result.is_err());
    }

    assert_eq!(table.seats(), before);
    table.start_hand_with_entropy(HandPreparation::new(hand(1), &[]), &mut entropy())?;
    assert_eq!(
        table.hand().ok_or("missing hand")?.total_value()?,
        amount(200)?
    );
    Ok(())
}

#[test]
fn registered_facts_are_owned_and_accounting_order_is_not_seat_order() -> TestResult {
    let mut table = table(6)?;
    let source = player(0, 101)?;
    let expected = source.participant();
    table.set_seat(seat(0)?, Some(source))?;
    table.set_seat(seat(3)?, Some(player(3, 200)?))?;
    table.start_hand_with_entropy(HandPreparation::new(hand(1), &[]), &mut entropy())?;

    table.set_availability(seat(0)?, Availability::SittingOut)?;
    table.set_seat(seat(5)?, Some(player(5, 300)?))?;

    let current = table.hand().ok_or("missing hand")?;
    assert_eq!(
        *current.snapshot().participant(expected.player_id())?,
        expected
    );
    assert_eq!(
        current
            .snapshot()
            .participants()
            .first()
            .ok_or("empty snapshot")?
            .player_id(),
        player(3, 200)?.participant().player_id()
    );
    assert_eq!(
        current.players().first().ok_or("empty players")?.seat(),
        seat(0)?
    );
    assert_eq!(current.player(seat(0)?)?.stack(), amount(91)?);
    assert_eq!(current.player(seat(5)?), Err(StartError::UnknownSeat));
    assert!(!format!("{table:?}").contains("rank:"));
    assert!(!format!("{table:?}").contains("suit:"));
    Ok(())
}
