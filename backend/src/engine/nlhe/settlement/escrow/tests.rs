use crate::engine::{
    chips::{BuyInBounds, ChangeTable, ChipConfig, CirculatingCap, Inventory},
    ids::{HandId, PlayerId},
    money::ChipAmount,
    nlhe::{
        betting::{Action, ActionRequest},
        seating::{Availability, SeatIndex, SeatedPlayer},
        state::{HandPreparation, NlheState},
    },
    outcome::GameOutcome,
    participants::Participant,
    types::SeatCount,
};
use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;
use uuid::Uuid;

#[test]
fn sole_winner_keeps_paid_chips_intact_when_award_and_refund_go_to_same_stack()
-> Result<(), Box<dyn std::error::Error>> {
    let buy_in = ChipAmount::new(42)?;
    let cap = CirculatingCap::new(1000)?;
    let config = ChipConfig::custom(
        BuyInBounds {
            small_blind: ChipAmount::new(5)?,
            big_blind: ChipAmount::new(12)?,
            minimum: buy_in,
            starting: buy_in,
            maximum: buy_in,
        },
        &[(1, 2), (5, 0), (10, 4)],
        cap,
    )?;
    let big = config.admit(buy_in, ChipAmount::ZERO)?;
    let small = Inventory::new(big.denominations(), &[0, 2, 1], cap)?;
    let solver = ChangeTable::custom(big.denominations(), cap)?;
    let mut table = NlheState::new(SeatCount::new(2)?, config, None);
    let winner = PlayerId::from_uuid(Uuid::from_u128(1));
    let folder = PlayerId::from_uuid(Uuid::from_u128(2));
    for (seat, (player, chips)) in [(winner, small), (folder, big)].into_iter().enumerate() {
        table.set_seat(
            SeatIndex::new(seat)?,
            Some(SeatedPlayer::new(
                Participant::new(player, None, chips.value()),
                Some(chips),
                Availability::Ready,
            )?),
        )?;
    }
    table.start_hand_with_entropy(
        HandPreparation::new(HandId::from_uuid(Uuid::from_u128(1)), &[&solver]),
        &mut ChaCha20Rng::seed_from_u64(1),
    )?;
    table.apply_action(
        winner,
        ActionRequest::new(Action::AllIn).with_solver(&solver),
    )?;

    table.apply_action(
        folder,
        ActionRequest::new(Action::Fold).with_solver(&solver),
    )?;

    let pending = table.pending_outcome().ok_or("settlement")?;
    let result = pending.settlement().results().first().ok_or("result")?;
    assert_eq!((result.award().value(), result.refund().value()), (24, 8));
    let winner = pending.players().first().ok_or("winner")?;
    assert_eq!(winner.inventory().ok_or("inventory")?.counts(), [2, 2, 2]);
    Ok(())
}
