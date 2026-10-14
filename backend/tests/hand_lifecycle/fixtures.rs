use openholdem_backend::engine::{
    chips::{BuyInBounds, ChipConfig, CirculatingCap},
    ids::{HandId, PlayerId, UserId},
    money::ChipAmount,
    nlhe::{
        seating::{SeatIndex, SeatedPlayer},
        state::NlheState,
    },
    participants::Participant,
    types::SeatCount,
};
use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;
use uuid::Uuid;

pub use openholdem_backend::engine::nlhe::seating::Availability;
pub use openholdem_backend::engine::nlhe::state::HandPreparation;
pub type TestResult = Result<(), Box<dyn std::error::Error>>;

pub fn amount(value: u64) -> Result<ChipAmount, Box<dyn std::error::Error>> {
    Ok(ChipAmount::new(value)?)
}

pub fn seat(index: usize) -> Result<SeatIndex, Box<dyn std::error::Error>> {
    Ok(SeatIndex::new(index)?)
}

pub const fn hand(value: u128) -> HandId {
    HandId::from_uuid(Uuid::from_u128(value))
}

pub fn entropy() -> ChaCha20Rng {
    ChaCha20Rng::from_seed([19; 32])
}

pub fn player(index: usize, value: u64) -> Result<SeatedPlayer, Box<dyn std::error::Error>> {
    let identity = u128::try_from(index)? + 1;
    Ok(SeatedPlayer::new(
        Participant::new(
            PlayerId::from_uuid(Uuid::from_u128(100 - identity)),
            Some(UserId::from_uuid(Uuid::from_u128(identity))),
            amount(value)?,
        ),
        None,
        Availability::Ready,
    )?)
}

pub fn table(count: u32) -> Result<NlheState, Box<dyn std::error::Error>> {
    table_after(count, None)
}

pub fn table_after(
    count: u32,
    previous: Option<openholdem_backend::engine::nlhe::seating::Positions>,
) -> Result<NlheState, Box<dyn std::error::Error>> {
    let config = ChipConfig::automatic(
        BuyInBounds {
            small_blind: amount(10)?,
            big_blind: amount(20)?,
            minimum: amount(100)?,
            starting: amount(100)?,
            maximum: amount(1000)?,
        },
        CirculatingCap::new(1_000_000)?,
    )?;
    Ok(NlheState::new(SeatCount::new(count)?, config, previous))
}
