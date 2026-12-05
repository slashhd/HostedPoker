use super::NlheGame;
use crate::{
    engine::{
        chips::{CirculatingCap, Inventory},
        errors::EngineError,
        ids::PlayerId,
        money::ChipAmount,
        participants::Participant,
        traits::GameEngine,
    },
    ws::{
        game::{RoomGame, SeatGrant},
        settings::{RoomSettings, RoomSettingsInput},
    },
};

#[test]
fn repeated_rebuys_retain_only_distinct_sufficient_solver_tables()
-> Result<(), Box<dyn std::error::Error>> {
    let settings = RoomSettings::parse(RoomSettingsInput::defaults("Rebuy solver ownership")?)?;
    let player = PlayerId::from_uuid(uuid::Uuid::from_u128(1));
    let template = settings
        .chip_config()
        .admit(ChipAmount::new(1000)?, ChipAmount::ZERO)?;
    let empty = Inventory::new(
        template.denominations(),
        &vec![0; template.counts().len()],
        CirculatingCap::new(1_000_000)?,
    )?;
    let grant = SeatGrant {
        index: 0,
        participant: Participant::new(player, None, ChipAmount::ZERO),
        inventory: Some(empty),
    };
    let initial = SeatGrant {
        index: 0,
        participant: Participant::new(player, None, ChipAmount::new(1000)?),
        inventory: Some(template),
    };
    let mut game = NlheGame::new(&settings, &[initial], None)?;
    game.release(player)?;
    game.admit(grant.clone())?;
    assert_eq!(game.solvers.len(), 1);

    for value in [1000, 1500, 10_000, 9000].into_iter().cycle().take(64) {
        let amount = ChipAmount::new(value)?;
        game.rebuy(player, amount)?;
        let balance = game.balance(player)?;
        assert_eq!(balance.stack, amount);
        let inventory = balance.inventory.ok_or("physical rebuy inventory")?;
        assert_eq!(inventory.value(), amount);
        assert!(game.solver_tables().any(|solver| {
            solver.denominations() == inventory.denominations() && solver.cap().value() >= 1_000_000
        }));
        let before = game.project_for(player)?;
        let retained = game.solvers.len();
        assert_eq!(game.rebuy(player, amount), Err(EngineError::IllegalAction));
        assert_eq!(game.project_for(player)?, before);
        assert_eq!(game.solvers.len(), retained);
        game.release(player)?;
        game.admit(grant.clone())?;
    }

    assert_eq!(
        game.solvers.len(),
        1,
        "every rebuy must use the room's existing solver"
    );
    Ok(())
}
