use openholdem_backend::engine::{
    chips::{BuyInBounds, ChipConfig, CirculatingCap},
    ids::{HandId, PlayerId, UserId},
    money::ChipAmount,
    nlhe::{
        betting::{Action, ActionRequest, BettingPhase},
        seating::{Availability, SeatIndex, SeatedPlayer},
        state::{HandPreparation, NlheState},
    },
    participants::Participant,
    types::SeatCount,
};
use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;
use uuid::Uuid;

pub type TestResult = Result<(), Box<dyn std::error::Error>>;

pub fn amount(value: u64) -> ChipAmount {
    ChipAmount::new(value).unwrap_or_else(|error| unreachable!("fixture amount: {error}"))
}

pub fn seat(index: usize) -> SeatIndex {
    SeatIndex::new(index).unwrap_or_else(|error| unreachable!("fixture seat: {error}"))
}

pub fn principal(index: usize) -> PlayerId {
    let index =
        u128::try_from(index).unwrap_or_else(|error| unreachable!("fixture identity: {error}"));
    PlayerId::from_uuid(Uuid::from_u128(100 - index))
}

pub const fn hand_id(value: u128) -> HandId {
    HandId::from_uuid(Uuid::from_u128(value))
}

pub fn table(stacks: &[u64]) -> Result<NlheState, Box<dyn std::error::Error>> {
    let config = ChipConfig::automatic(
        BuyInBounds {
            small_blind: amount(1),
            big_blind: amount(2),
            minimum: amount(2),
            starting: amount(100),
            maximum: amount(100_000),
        },
        CirculatingCap::new(1_000_000)?,
    )?;
    let mut table = NlheState::new(SeatCount::new(10)?, config, None);
    for (index, &stack) in stacks.iter().enumerate() {
        table.set_seat(
            seat(index),
            Some(SeatedPlayer::new(
                Participant::new(
                    principal(index),
                    Some(UserId::from_uuid(Uuid::from_u128(
                        u128::try_from(index)? + 1,
                    ))),
                    amount(stack),
                ),
                None,
                Availability::Ready,
            )?),
        )?;
    }
    Ok(table)
}

pub fn start(table: &mut NlheState, seed: u64) -> TestResult {
    table.start_hand_with_entropy(
        HandPreparation::new(hand_id(1), &[]),
        &mut ChaCha20Rng::seed_from_u64(seed),
    )?;
    Ok(())
}

pub fn act(table: &mut NlheState, index: usize, action: Action) -> TestResult {
    table.apply_action(principal(index), ActionRequest::new(action))?;
    Ok(())
}

pub fn shove_to_end(table: &mut NlheState) -> TestResult {
    loop {
        let hand = table.hand().ok_or("hand")?;
        let actor = match hand.betting().phase() {
            BettingPhase::Complete(_) => return Ok(()),
            BettingPhase::Acting(actor) => actor,
        };
        let player = hand.player(actor)?.participant().player_id();
        let legal = table.legal_actions(player)?;
        let action = if legal.all_in_to.is_some() {
            Action::AllIn
        } else if legal.call_amount.is_some() {
            Action::Call
        } else {
            Action::Check
        };
        table.apply_action(player, ActionRequest::new(action))?;
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Observation {
    seats: Vec<Option<SeatedPlayer>>,
    players: Vec<openholdem_backend::engine::nlhe::state::HandPlayer>,
    snapshot: openholdem_backend::engine::participants::HandStart,
    round: openholdem_backend::engine::nlhe::betting::BettingRound,
    board: Vec<openholdem_backend::engine::cards::Card>,
    holes: Vec<[openholdem_backend::engine::cards::Card; 2]>,
    remaining: usize,
}

pub fn observe(table: &NlheState) -> Result<Observation, Box<dyn std::error::Error>> {
    let hand = table.hand().ok_or("hand")?;
    Ok(Observation {
        seats: table.seats().to_vec(),
        players: hand.players().to_vec(),
        snapshot: hand.snapshot().clone(),
        round: *hand.betting(),
        board: hand.deal().board().to_vec(),
        holes: hand
            .players()
            .iter()
            .map(|player| {
                hand.deal()
                    .hole_cards(player.seat())
                    .copied()
                    .ok_or("holes")
            })
            .collect::<Result<_, _>>()?,
        remaining: hand.deal().remaining(),
    })
}
