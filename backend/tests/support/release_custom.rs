use super::fixture::{Result, act, hand, player};
use openholdem_backend::{
    engine::{
        chips::{CirculatingCap, Denominations, Inventory, SolverCache},
        money::ChipAmount,
        nlhe::betting::Action,
        outcome::GameOutcome,
        participants::Participant,
        traits::GameEngine,
    },
    ws::{
        game::{RoomGame, SeatGrant},
        nlhe::NlheGame,
        settings::{RoomSettings, RoomSettingsInput},
    },
};

#[test]
fn custom_release_keeps_owned_solver_and_exact_committed_inventory() -> Result {
    for physical in [false, true] {
        let cap = CirculatingCap::new(1_000_000)?;
        let key = Denominations::new(&[1, 3, 4])?;
        let mut pool = SolverCache::new(cap);
        let lease = pool.lease(&key)?;
        let mut input = RoomSettingsInput::defaults("Custom release")?;
        input.custom = Some(vec![(1, 0), (3, 0), (4, 500)]);
        input.visuals = physical;
        let settings = RoomSettings::parse(input)?;
        let grants = [0, 2, 5]
            .map(|index| {
                Ok(SeatGrant {
                    index,
                    participant: Participant::new(player(index), None, ChipAmount::new(2000)?),
                    inventory: physical
                        .then(|| Inventory::new(&key, &[0, 0, 500], cap))
                        .transpose()?,
                })
            })
            .into_iter()
            .collect::<Result<Vec<_>>>()?;
        let mut game = NlheGame::new(&settings, &grants, Some(lease))?;
        for coin in 5..=12 {
            pool.table(&Denominations::new(&[1, coin])?)?;
        }
        assert!(!pool.contains(&key));
        assert_eq!(pool.resident_count(), 9);
        let builds = pool.build_count();
        game.start_hand(game.prepare_start(hand(1))?)?;
        act(&mut game, Action::Fold)?;
        act(&mut game, Action::Fold)?;
        let identity = game
            .pending_outcome()
            .ok_or("pending")?
            .settlement()
            .identity();
        game.commit_outcome(identity)?;

        let released = game.release(player(2))?;

        assert_eq!(released.stack.value(), 1990);
        assert_eq!(
            released.inventory.as_ref().map(Inventory::counts),
            physical.then_some([0, 2, 496].as_slice())
        );
        assert_eq!(pool.resident_count(), 9);
        game.start_hand(game.prepare_start(hand(2))?)?;
        assert_eq!(game.project_for(player(0))?.actor, Some(player(5)));
        assert_eq!(pool.build_count(), builds);
        drop(game);
        assert_eq!(pool.resident_count(), 8);
        drop(pool);
    }
    Ok(())
}
