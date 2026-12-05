use crate::{
    backend, fake,
    fixture::{Result, act, hand, player},
    rebuy_fixture::{amount, games},
};
use backend::{
    engine::{
        chips::{Denominations, Inventory},
        errors::EngineError,
        nlhe::betting::Action,
        outcome::GameOutcome,
        traits::GameEngine,
    },
    protocol::adapter::RoomAdapter,
    ws::game::RoomGame,
};

fn denied<G: RoomGame>(game: &mut G, target: u32, expected: EngineError) -> Result
where
    G::View: PartialEq + std::fmt::Debug,
    G::Outcome: Clone + PartialEq + std::fmt::Debug,
{
    let views = [0, 2, 5]
        .map(|index| game.project_for(player(index)))
        .into_iter()
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let balance = game.balance(player(5))?;
    let pending = game.pending_outcome().cloned();
    let actor = game.current_actor();
    assert_eq!(game.rebuy(player(target), amount(1000)?), Err(expected));
    let after = [0, 2, 5]
        .map(|index| game.project_for(player(index)))
        .into_iter()
        .collect::<std::result::Result<Vec<_>, _>>()?;
    assert_eq!(after, views);
    assert_eq!(game.pending_outcome(), pending.as_ref());
    assert_eq!(game.current_actor(), actor);
    assert_eq!(game.balance(player(5))?.stack, balance.stack);
    assert_eq!(game.balance(player(5))?.inventory, balance.inventory);
    assert!(!game.is_sitting_out(player(5))?);
    Ok(())
}

#[test]
fn unknown_and_unresolved_rebuy_preserve_waiting_playing_and_pending_state() -> Result {
    for physical in [false, true] {
        for custom in [false, true] {
            let (mut real, mut fake, _) = games(physical, custom)?;
            denied(&mut real, 9, EngineError::UnknownParticipant(player(9)))?;
            denied(&mut fake, 9, EngineError::UnknownParticipant(player(9)))?;
            real.start_hand(real.prepare_start(hand(1))?)?;
            fake.start_hand(fake.prepare_start(hand(1))?)?;
            for target in [0, 5, 9] {
                let expected = if target == 9 {
                    EngineError::UnknownParticipant(player(9))
                } else {
                    EngineError::HandInProgress
                };
                denied(&mut real, target, expected)?;
                denied(&mut fake, target, expected)?;
            }
            act(&mut real, Action::Fold)?;
            fake.apply_action(player(0), fake::Action::Finish {})?;
            assert!(real.pending_outcome().is_some());
            assert!(fake.pending_outcome().is_some());
            denied(&mut real, 5, EngineError::HandInProgress)?;
            denied(&mut fake, 5, EngineError::HandInProgress)?;
        }
    }
    Ok(())
}

#[test]
fn committed_rebuy_retains_result_positions_and_solver_for_actual_next_hand() -> Result {
    for physical in [false, true] {
        for custom in [false, true] {
            let (mut game, _, mut pool) = games(physical, custom)?;
            let custom_key = Denominations::new(&[1, 3, 4])?;
            if custom {
                for coin in 5..=12 {
                    pool.table(&Denominations::new(&[1, coin])?)?;
                }
                assert!(!pool.contains(&custom_key));
                assert_eq!(pool.resident_count(), 9);
            }
            let builds = pool.build_count();
            game.start_hand(game.prepare_start(hand(1))?)?;
            act(&mut game, Action::Fold)?;
            let pending = game.pending_outcome().cloned().ok_or("pending")?;
            let identity = pending.settlement().identity();
            game.commit_outcome(identity)?;
            let value = if custom { 1000 } else { 10_000 };
            let mut expected = game.project_for(player(5))?;
            let seat = expected
                .seats
                .iter_mut()
                .find(|s| s.player_id == player(5))
                .ok_or("seat")?;
            seat.stack = amount(value)?;
            let inventory = if physical {
                let (denominations, counts) = if custom {
                    (vec![1, 3, 4], vec![2, 6, 245])
                } else {
                    (vec![1, 5, 25, 100, 500, 1000], vec![20, 11, 1, 4, 1, 9])
                };
                Some(Inventory::new(
                    &Denominations::new(&denominations)?,
                    &counts,
                    backend::engine::chips::CirculatingCap::new(1_000_000)?,
                )?)
            } else {
                None
            };
            seat.inventory.clone_from(&inventory);

            game.rebuy(player(5), amount(value)?)?;

            assert_eq!(game.project_for(player(5))?, expected);
            assert!(game.pending_outcome().is_none());
            assert_eq!(
                game.commit_outcome(identity),
                Err(EngineError::OutcomeNotPending)
            );
            assert_eq!(
                game.rebuy(player(5), amount(value)?),
                Err(EngineError::IllegalAction)
            );
            let start = game.prepare_start(hand(2))?;
            assert_eq!(
                start.participant(player(5))?.starting_stack(),
                amount(value)?
            );
            game.start_hand(start)?;
            let next = game.project_for(player(5))?;
            assert_eq!(next.last_result, expected.last_result);
            assert_eq!(next.actor, Some(player(5)));
            assert_eq!(
                next.seats
                    .iter()
                    .map(|s| (s.seat.value(), s.hand_commitment.value()))
                    .collect::<Vec<_>>(),
                [(0, 20), (2, 0), (5, 10)]
            );
            assert_eq!(game.balance(player(5))?.stack, amount(value - 10)?);
            act(&mut game, Action::Fold)?;
            act(&mut game, Action::Fold)?;
            let outcome = game
                .pending_outcome()
                .ok_or("next pending")?
                .settlement()
                .identity();
            game.commit_outcome(outcome)?;
            assert_eq!(pool.build_count(), builds);
            drop(game);
            assert_eq!(pool.resident_count(), if custom { 8 } else { 0 });
        }
    }
    Ok(())
}

#[test]
fn fake_committed_rebuy_is_consumed_by_next_hand_without_resetting_result() -> Result {
    let (_, mut game, _) = games(true, true)?;
    game.start_hand(game.prepare_start(hand(1))?)?;
    game.apply_action(player(0), fake::Action::Finish {})?;
    let pending = game.pending_outcome().cloned().ok_or("pending")?;
    game.commit_outcome(pending.identity())?;
    let before = fake::Adapter::encode_view(game.project_for(player(0))?);
    game.rebuy(player(5), amount(1000)?)?;
    assert_eq!(game.project_for(player(0))?, before);
    assert_eq!(
        game.commit_outcome(pending.identity()),
        Err(EngineError::OutcomeNotPending)
    );
    let start = game.prepare_start(hand(2))?;
    assert_eq!(
        start.participant(player(5))?.starting_stack(),
        amount(1000)?
    );
    game.start_hand(start)?;
    assert_eq!(game.balance(player(5))?.stack, amount(1000)?);
    assert_eq!(
        game.balance(player(5))?
            .inventory
            .as_ref()
            .map(Inventory::counts),
        Some([2, 6, 245].as_slice())
    );
    Ok(())
}
