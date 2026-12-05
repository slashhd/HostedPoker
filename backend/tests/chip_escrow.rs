//! Physical chip conservation across payments and durable hand settlement.

mod chip_escrow {
    pub mod accounting;
}

use openholdem_backend::engine::{
    chips::{
        BuyInBounds, ChangeTable, ChipConfig, ChipError, CirculatingCap, Denominations, Inventory,
    },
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

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn table(
    counts: &[[u32; 3]],
    physical: bool,
    seed: u64,
) -> Result<(NlheState, ChangeTable), Box<dyn std::error::Error>> {
    let cap = CirculatingCap::new(1000)?;
    let config = ChipConfig::custom(
        BuyInBounds {
            small_blind: ChipAmount::new(5)?,
            big_blind: ChipAmount::new(10)?,
            minimum: ChipAmount::new(100)?,
            starting: ChipAmount::new(100)?,
            maximum: ChipAmount::new(100)?,
        },
        &[(1, 0), (5, 0), (10, 10)],
        cap,
    )?;
    let values = Denominations::new(&[1, 5, 10])?;
    let solver = ChangeTable::custom(&values, cap)?;
    let mut state = NlheState::new(SeatCount::new(6)?, config, None);
    for (index, counts) in counts.iter().enumerate() {
        let inventory = Inventory::new(&values, counts, cap)?;
        let player = PlayerId::from_uuid(Uuid::from_u128(u128::try_from(index)? + 1));
        state.set_seat(
            SeatIndex::new(index)?,
            Some(SeatedPlayer::new(
                Participant::new(player, None, inventory.value()),
                physical.then_some(inventory),
                Availability::Ready,
            )?),
        )?;
    }
    state.start_hand_with_entropy(
        HandPreparation::new(HandId::from_uuid(Uuid::from_u128(1)), &[&solver]),
        &mut ChaCha20Rng::seed_from_u64(seed),
    )?;
    Ok((state, solver))
}

#[test]
fn two_paid_fives_remain_two_fives_until_and_after_commit() -> TestResult {
    let (mut state, _) = table(&[[0, 1, 0], [0, 1, 0]], true, 1)?;
    let hand = state.hand().ok_or("hand")?;
    for player in hand.players() {
        assert_eq!(player.inventory().ok_or("stack")?.counts(), [0, 0, 0]);
        assert_eq!(
            player.contribution_inventory().ok_or("escrow")?.counts(),
            [0, 1, 0]
        );
    }
    let pending = state.pending_outcome().ok_or("pending")?.clone();
    let combined = pending.players().iter().try_fold(
        hand.players()
            .first()
            .ok_or("player")?
            .inventory()
            .ok_or("stack")?
            .empty(),
        |bag, player| bag.merge(player.inventory().ok_or(ChipError::InventoryMismatch)?),
    )?;
    assert_eq!(combined.counts(), [0, 2, 0]);
    assert!(state.committed_outcome().is_none());

    state.commit_outcome(pending.settlement().identity())?;

    for (player, prepared) in state
        .hand()
        .ok_or("hand")?
        .players()
        .iter()
        .zip(pending.players())
    {
        assert_eq!(player.inventory(), prepared.inventory());
    }
    Ok(())
}

#[test]
fn unmatched_refund_uses_the_losing_players_original_fives() -> TestResult {
    let (mut state, solver) = table(&[[0, 5, 0], [0, 1, 1]], true, 1)?;
    let first = PlayerId::from_uuid(Uuid::from_u128(1));
    let second = PlayerId::from_uuid(Uuid::from_u128(2));
    state.apply_action(
        first,
        ActionRequest::new(Action::AllIn).with_solver(&solver),
    )?;

    state.apply_action(
        second,
        ActionRequest::new(Action::Call).with_solver(&solver),
    )?;

    let pending = state.pending_outcome().ok_or("pending")?;
    let result = pending
        .settlement()
        .results()
        .iter()
        .find(|result| result.player_id() == first)
        .ok_or("result")?;
    assert_eq!(result.refund().value(), 10);
    assert_eq!(result.award().value(), 0);
    let loser = pending
        .players()
        .iter()
        .find(|player| player.player_id() == first)
        .ok_or("loser")?;
    assert_eq!(loser.inventory().ok_or("inventory")?.counts(), [0, 2, 0]);
    Ok(())
}
