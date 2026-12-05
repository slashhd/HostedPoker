use crate::{backend, fake};
use backend::{
    engine::{
        chips::{CirculatingCap, Inventory, SolverCache},
        ids::{HandId, PlayerId, UserId},
        money::ChipAmount,
        nlhe::betting::Action,
        participants::Participant,
        traits::GameEngine,
    },
    ws::{
        game::RoomGame,
        game::SeatGrant,
        nlhe::{NlheAction, NlheGame},
        settings::{RoomSettings, RoomSettingsInput},
    },
};

pub type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

pub fn player(index: u32) -> PlayerId {
    PlayerId::from_uuid(uuid::Uuid::from_u128(u128::from(index) + 1))
}

pub const fn hand(index: u128) -> HandId {
    HandId::from_uuid(uuid::Uuid::from_u128(index))
}

pub fn act(game: &mut NlheGame, action: Action) -> Result {
    let actor = game.current_actor().ok_or("actor")?;
    Ok(game.apply_action(
        actor,
        NlheAction {
            action,
            selection: None,
        },
    )?)
}

pub fn amount(value: u64) -> Result<ChipAmount> {
    Ok(ChipAmount::new(value)?)
}

pub const fn user() -> UserId {
    UserId::from_uuid(uuid::Uuid::from_u128(42))
}

pub fn settings(physical: bool, custom: bool) -> Result<RoomSettings> {
    let mut input = RoomSettingsInput::defaults("Rebuy bridge")?;
    input.visuals = physical;
    input.bounds.minimum = amount(100)?;
    input.bounds.starting = amount(1000)?;
    if custom {
        input.custom = Some(vec![(4, 245), (1, 2), (3, 6)]);
    }
    Ok(RoomSettings::parse(input)?)
}

pub fn grant(index: u32, stack: ChipAmount, inventory: Option<Inventory>) -> SeatGrant {
    SeatGrant {
        index,
        participant: Participant::new(player(index), (index == 5).then_some(user()), stack),
        inventory,
    }
}

pub fn games(physical: bool, custom: bool) -> Result<(NlheGame, fake::FakeGame, SolverCache)> {
    let settings = settings(physical, custom)?;
    let cap = CirculatingCap::new(1_000_000)?;
    let template = settings
        .chip_config()
        .admit(amount(1000)?, ChipAmount::ZERO)?;
    let mut pool = SolverCache::new(cap);
    let lease = custom
        .then(|| pool.lease(template.denominations()))
        .transpose()?;
    let inventory = physical.then_some(template);
    let empty = inventory
        .as_ref()
        .map(|inventory| {
            Inventory::new(
                inventory.denominations(),
                &vec![0; inventory.counts().len()],
                cap,
            )
        })
        .transpose()?;
    let grants = [
        grant(0, amount(1000)?, inventory.clone()),
        grant(2, amount(1000)?, inventory),
        grant(5, ChipAmount::ZERO, empty),
    ];
    Ok((
        NlheGame::new(&settings, &grants, lease)?,
        fake::FakeGame::new(&settings, &grants)?,
        pool,
    ))
}
