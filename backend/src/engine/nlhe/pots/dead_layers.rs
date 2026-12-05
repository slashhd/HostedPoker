use super::*;
use crate::engine::{
    chips::{BuyInBounds, ChipConfig, CirculatingCap},
    ids::HandId,
    nlhe::{
        seating::{Availability, SeatIndex, SeatedPlayer},
        state::{HandPreparation, NlheState},
    },
    participants::Participant,
    types::{PlayerStatus, SeatCount},
};
use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;
use uuid::Uuid;

#[test]
fn dead_layers_merge_into_the_nearest_eligible_pot_without_absorbing_refunds()
-> Result<(), Box<dyn std::error::Error>> {
    let bounds = BuyInBounds {
        small_blind: ChipAmount::new(1)?,
        big_blind: ChipAmount::new(2)?,
        minimum: ChipAmount::new(2)?,
        starting: ChipAmount::new(200)?,
        maximum: ChipAmount::new(200)?,
    };
    let config = ChipConfig::automatic(bounds, CirculatingCap::new(1000)?)?;
    let mut table = NlheState::new(SeatCount::new(4)?, config, None);
    let identities = [1, 2, 3, 4].map(|id| PlayerId::from_uuid(Uuid::from_u128(id)));
    for (index, identity) in identities.iter().enumerate() {
        table.set_seat(
            SeatIndex::new(index)?,
            Some(SeatedPlayer::new(
                Participant::new(*identity, None, bounds.starting),
                None,
                Availability::Ready,
            )?),
        )?;
    }
    table.start_hand_with_entropy(
        HandPreparation::new(HandId::from_uuid(Uuid::from_u128(10)), &[]),
        &mut ChaCha20Rng::from_seed([31; 32]),
    )?;
    let hand = table.hand.as_mut().ok_or("hand")?;
    for (player, (committed, status)) in hand.players.iter_mut().zip([
        (1, PlayerStatus::Active),
        (2, PlayerStatus::Active),
        (100, PlayerStatus::Folded),
        (150, PlayerStatus::Folded),
    ]) {
        player.committed = ChipAmount::new(committed)?;
        player.stack = bounds.starting.checked_sub(player.committed)?;
        player.status = status;
    }

    let layers = contribution_layers(hand)?;

    let [first, second, _, fourth] = identities;
    assert_eq!(
        layers,
        [
            ContributionLayer::Pot(Pot {
                amount: ChipAmount::new(4)?,
                eligible: vec![first, second]
            }),
            ContributionLayer::Pot(Pot {
                amount: ChipAmount::new(199)?,
                eligible: vec![second]
            }),
            ContributionLayer::Refund {
                player_id: fourth,
                amount: ChipAmount::new(50)?
            },
        ]
    );
    Ok(())
}
