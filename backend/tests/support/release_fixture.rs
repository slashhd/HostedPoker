use openholdem_backend::{
    engine::{
        chips::{ChipConfig, CirculatingCap},
        errors::EngineError,
        ids::{HandId, PlayerId},
        money::ChipAmount,
        nlhe::betting::Action,
        participants::Participant,
        traits::GameEngine,
    },
    ws::{
        game::{RoomGame, SeatGrant},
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

pub fn settings(physical: bool) -> Result<RoomSettings> {
    let mut input = RoomSettingsInput::defaults("Release fixture")?;
    input.visuals = physical;
    Ok(RoomSettings::parse(input)?)
}

pub fn grant(index: u32, stack: u64, physical: bool) -> Result<SeatGrant> {
    Ok(SeatGrant {
        index,
        participant: Participant::new(player(index), None, ChipAmount::new(stack)?),
        inventory: if physical {
            Some(
                ChipConfig::automatic(settings(true)?.bounds(), CirculatingCap::new(1_000_000)?)?
                    .admit(ChipAmount::new(stack)?, ChipAmount::ZERO)?,
            )
        } else {
            None
        },
    })
}

pub fn game(physical: bool) -> Result<NlheGame> {
    Ok(NlheGame::new(
        &settings(physical)?,
        &[
            grant(0, 2000, physical)?,
            grant(2, 2000, physical)?,
            grant(5, 2000, physical)?,
        ],
        None,
    )?)
}

pub fn act(game: &mut NlheGame, action: Action) -> Result {
    let actor = game.current_actor().ok_or("missing actor")?;
    Ok(game.apply_action(
        actor,
        NlheAction {
            action,
            selection: None,
        },
    )?)
}

pub fn denied(game: &mut NlheGame, target: PlayerId, expected: EngineError) -> Result {
    let before = [player(0), player(2), player(5), player(4)]
        .map(|recipient| game.project_for(recipient))
        .into_iter()
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let outcome = game.pending_outcome().cloned();
    let actor = game.current_actor();
    assert_eq!(game.release(target).err(), Some(expected));
    let after = [player(0), player(2), player(5), player(4)]
        .map(|recipient| game.project_for(recipient))
        .into_iter()
        .collect::<std::result::Result<Vec<_>, _>>()?;
    assert_eq!(before, after);
    assert_eq!(game.pending_outcome(), outcome.as_ref());
    assert_eq!(game.current_actor(), actor);
    Ok(())
}
