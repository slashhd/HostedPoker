use openholdem_backend::engine::{
    cards::Card,
    chips::{BuyInBounds, ChipConfig, CirculatingCap},
    ids::{HandId, PlayerId, UserId},
    money::ChipAmount,
    nlhe::{
        betting::{Action, ActionRequest, BettingRound},
        seating::{Availability, Positions, SeatIndex, SeatedPlayer},
        state::{HandPlayer, HandPreparation, NlheState},
    },
    participants::{HandStart, Participant},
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
    let identity =
        u128::try_from(index).unwrap_or_else(|error| unreachable!("fixture identity: {error}"));
    PlayerId::from_uuid(Uuid::from_u128(100 - identity))
}

pub fn table(stacks: &[u64]) -> Result<NlheState, Box<dyn std::error::Error>> {
    let config = ChipConfig::automatic(
        BuyInBounds {
            small_blind: amount(50),
            big_blind: amount(100),
            minimum: amount(100),
            starting: amount(1000),
            maximum: amount(100_000),
        },
        CirculatingCap::new(1_000_000)?,
    )?;
    let mut table = NlheState::new(
        openholdem_backend::engine::types::SeatCount::new(u32::try_from(stacks.len())?)?,
        config,
        None,
    );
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

pub fn start(table: &mut NlheState) -> TestResult {
    table.start_hand_with_entropy(
        HandPreparation::new(HandId::from_uuid(Uuid::from_u128(1)), &[]),
        &mut ChaCha20Rng::from_seed([31; 32]),
    )?;
    Ok(())
}

pub fn act(table: &mut NlheState, index: usize, action: Action) -> TestResult {
    table.apply_action(principal(index), ActionRequest::new(action))?;
    Ok(())
}

pub fn cumulative() -> Result<NlheState, Box<dyn std::error::Error>> {
    let mut table = table(&[300, 1000, 225, 1000])?;
    start(&mut table)?;
    act(&mut table, 1, Action::Call)?;
    act(&mut table, 2, Action::Check)?;
    for index in [3, 0] {
        act(&mut table, index, Action::Call)?;
    }
    act(&mut table, 1, Action::BetTo(amount(100)))?;
    act(&mut table, 2, Action::AllIn)?;
    act(&mut table, 3, Action::Call)?;
    act(&mut table, 0, Action::AllIn)?;
    Ok(table)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Observation {
    seats: Vec<Option<SeatedPlayer>>,
    participants: HandStart,
    players: Vec<HandPlayer>,
    positions: Positions,
    round: BettingRound,
    board: Vec<Card>,
    holes: Vec<[Card; 2]>,
    remaining: usize,
}

pub fn observe(table: &NlheState) -> Result<Observation, Box<dyn std::error::Error>> {
    let hand = table.hand().ok_or("missing hand")?;
    Ok(Observation {
        seats: table.seats().to_vec(),
        participants: hand.snapshot().clone(),
        players: hand.players().to_vec(),
        positions: hand.positions(),
        round: *hand.betting(),
        board: hand.deal().board().to_vec(),
        holes: hand
            .players()
            .iter()
            .map(|player| {
                hand.deal()
                    .hole_cards(player.seat())
                    .copied()
                    .ok_or("missing cards")
            })
            .collect::<Result<_, _>>()?,
        remaining: hand.deal().remaining(),
    })
}
