use super::*;
use backend::{
    engine::{
        chips::{CirculatingCap, Denominations, Inventory, SolverCache},
        money::ChipAmount,
        participants::Participant,
    },
    ws::{
        game::SeatGrant,
        nlhe::NlheGame,
        settings::{RoomSettings, RoomSettingsInput},
    },
};

#[test]
fn automatic_departure_prepares_exact_balances_after_the_blinds_fold() -> Result {
    let mut game = game(true)?;
    game.start_hand(game.prepare_start(hand(1))?)?;
    act(&mut game, Action::Fold)?;
    let before = game.balance(player(5))?;

    let outcome = RoomGame::depart_hand(&mut game, player(5))?;

    assert_eq!(
        outcome,
        HandDeparture {
            opportunity: ActionOpportunity::Replaced,
            participation: HandParticipation::Frozen,
        }
    );
    assert_eq!(game.balance(player(5))?.stack, before.stack);
    assert_eq!(game.balance(player(5))?.inventory, before.inventory);
    let pending = game.pending_outcome().ok_or("pending")?;
    assert_eq!(pending.settlement().start().participants().len(), 3);
    assert_eq!(
        pending
            .players()
            .iter()
            .map(|p| p.stack().value())
            .sum::<u64>(),
        6000
    );
    for player in pending.players() {
        assert_eq!(
            player.inventory().ok_or("inventory")?.value(),
            player.stack()
        );
    }
    let identity = pending.settlement().identity();
    game.commit_outcome(identity)?;
    assert_eq!(game.balance(player(2))?.stack.value(), 1990);
    assert_eq!(game.balance(player(5))?.stack.value(), 1990);
    assert_eq!(game.balance(player(0))?.stack.value(), 2020);
    assert_eq!(game.prepare_start(hand(2))?.participants().len(), 3);
    Ok(())
}

#[test]
fn automatic_departure_settles_different_buy_ins_using_the_room_denominations() -> Result {
    let grants = [
        grant(0, 2000, true)?,
        grant(2, 4000, true)?,
        grant(5, 2000, true)?,
    ];
    assert_eq!(
        grants
            .first()
            .and_then(|g| g.inventory.as_ref())
            .map(Inventory::denominations),
        grants
            .get(1)
            .and_then(|g| g.inventory.as_ref())
            .map(Inventory::denominations)
    );
    let mut game = NlheGame::new(&settings(true)?, &grants, None)?;
    game.start_hand(game.prepare_start(hand(1))?)?;
    act(&mut game, Action::Fold)?;

    RoomGame::depart_hand(&mut game, player(5))?;

    let pending = game.pending_outcome().ok_or("pending")?;
    assert_eq!(
        pending
            .players()
            .iter()
            .map(|p| p.stack().value())
            .sum::<u64>(),
        8000
    );
    for player in pending.players() {
        assert_eq!(
            player.inventory().ok_or("inventory")?.value(),
            player.stack()
        );
    }
    Ok(())
}

#[test]
fn custom_departure_uses_owned_solver_when_cache_entry_was_evicted() -> Result {
    for physical in [false, true] {
        let cap = CirculatingCap::new(1_000_000)?;
        let key = Denominations::new(&[1, 3, 4])?;
        let mut pool = SolverCache::new(cap);
        let lease = pool.lease(&key)?;
        let mut input = RoomSettingsInput::defaults("Custom departure")?;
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
        let builds = pool.build_count();
        game.start_hand(game.prepare_start(hand(1))?)?;
        act(&mut game, Action::Fold)?;

        let outcome = RoomGame::depart_hand(&mut game, player(5))?;

        assert_eq!(outcome.opportunity, ActionOpportunity::Replaced);
        let pending = game.pending_outcome().ok_or("pending")?;
        assert_eq!(pending.settlement().start().participants().len(), 3);
        for player in pending.players() {
            assert_eq!(
                player.inventory().map(Inventory::value),
                physical.then_some(player.stack())
            );
        }
        let identity = pending.settlement().identity();
        game.commit_outcome(identity)?;
        assert_eq!(game.balance(player(2))?.stack.value(), 1990);
        assert_eq!(
            game.balance(player(2))?
                .inventory
                .as_ref()
                .map(Inventory::counts),
            physical.then_some([2, 0, 497].as_slice())
        );
        assert_eq!(pool.build_count(), builds);
        game.start_hand(game.prepare_start(hand(2))?)?;
        assert_eq!(game.current_actor(), Some(player(5)));
    }
    Ok(())
}
