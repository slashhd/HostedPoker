//! Generic next-hand eligibility never rewrites dealt accounting.
#[path = "support/actor_fake.rs"]
mod fake;
#[path = "support/release_fixture.rs"]
mod fixture;
use backend::{
    engine::{
        chips::{CirculatingCap, Denominations, Inventory, SolverCache},
        errors::EngineError,
        money::ChipAmount,
        nlhe::betting::Action,
        outcome::GameOutcome,
        participants::Participant,
        traits::GameEngine,
    },
    protocol::adapter::RoomAdapter,
    ws::{
        game::{RoomGame, SeatGrant},
        nlhe::NlheGame,
        settings::{RoomSettings, RoomSettingsInput},
    },
};
use fixture::{Result, act, game, grant, hand, player, settings};
use openholdem_backend as backend;

fn eligibility_contract(mut game: impl RoomGame) -> Result {
    let balance = game.balance(player(2))?;
    let unknown = player(4);

    assert_eq!(
        game.set_sit_out(unknown, true),
        Err(EngineError::UnknownParticipant(unknown))
    );
    assert_eq!(
        game.is_sitting_out(unknown),
        Err(EngineError::UnknownParticipant(unknown))
    );
    assert!(game.set_sit_out(player(2), true)?);
    assert!(!game.set_sit_out(player(2), true)?);
    assert!(game.is_sitting_out(player(2))?);
    let next = game.prepare_start(hand(1))?;
    assert_eq!(
        next.participants()
            .iter()
            .map(|p| p.player_id())
            .collect::<Vec<_>>(),
        [player(0), player(5)]
    );
    assert_eq!(game.balance(player(2))?.stack, balance.stack);
    assert_eq!(game.balance(player(2))?.inventory, balance.inventory);
    assert!(game.set_sit_out(player(2), false)?);
    assert!(!game.set_sit_out(player(2), false)?);
    assert_eq!(game.prepare_start(hand(1))?.participants().len(), 3);
    game.admit(grant(4, 0, false)?)?;
    assert!(!game.is_sitting_out(unknown)?);
    assert!(game.set_sit_out(unknown, true)?);
    assert!(game.set_sit_out(unknown, false)?);
    assert_eq!(game.balance(unknown)?.stack, ChipAmount::ZERO);
    assert_eq!(game.prepare_start(hand(1))?.participants().len(), 3);
    Ok(())
}

#[test]
fn numeric_and_automatic_eligibility_are_atomic_and_zero_stack_ready_is_excluded() -> Result {
    for physical in [false, true] {
        let mut game = game(physical)?;
        fixture::denied(
            &mut game,
            player(4),
            EngineError::UnknownParticipant(player(4)),
        )?;
        eligibility_contract(game)?;
    }
    Ok(())
}

#[test]
fn fake_eligibility_filters_future_start_and_release_removes_entry() -> Result {
    let grants = [
        grant(0, 2000, true)?,
        grant(2, 2000, true)?,
        grant(5, 2000, true)?,
    ];
    eligibility_contract(fake::FakeGame::new(&settings(true)?, &grants)?)?;
    let mut game = fake::FakeGame::new(&settings(true)?, &grants)?;
    game.start_hand(game.prepare_start(hand(1))?)?;
    let before = fake::Adapter::encode_view(game.project_for(player(0))?);

    game.set_sit_out(player(0), true)?;

    assert_eq!(game.project_for(player(0))?, before);
    game.apply_action(player(0), fake::Action::Finish {})?;
    let pending = game.pending_outcome().cloned().ok_or("pending")?;
    game.set_sit_out(player(2), true)?;
    assert_eq!(game.pending_outcome(), Some(&pending));
    game.commit_outcome(pending.identity())?;
    game.release(player(2))?;
    assert_eq!(
        game.is_sitting_out(player(2)),
        Err(EngineError::UnknownParticipant(player(2)))
    );
    game.admit(grant(2, 2000, true)?)?;
    assert!(!game.is_sitting_out(player(2))?);
    Ok(())
}

#[test]
fn live_current_folded_and_all_in_metadata_preserve_dealt_views() -> Result {
    for physical in [false, true] {
        let mut game = game(physical)?;
        game.start_hand(game.prepare_start(hand(1))?)?;
        let current = game.current_actor().ok_or("actor")?;
        for target in [current, player(2)] {
            let before = game.project_for(current)?;
            game.set_sit_out(target, true)?;
            assert_eq!(game.project_for(current)?, before);
        }
        act(&mut game, Action::Fold)?;
        let before = game.project_for(current)?;
        game.set_sit_out(current, false)?;
        assert_eq!(game.project_for(current)?, before);
        act(&mut game, Action::AllIn)?;
        let before = game.project_for(current)?;
        game.set_sit_out(player(2), false)?;
        assert_eq!(game.project_for(current)?, before);
    }
    Ok(())
}

#[test]
fn pending_identity_and_same_object_committed_next_hand_retain_eligibility_and_positions() -> Result
{
    for physical in [false, true] {
        let mut game = game(physical)?;
        game.start_hand(game.prepare_start(hand(1))?)?;
        act(&mut game, Action::Fold)?;
        act(&mut game, Action::Fold)?;
        let pending = game.pending_outcome().cloned().ok_or("pending")?;
        let before = game.project_for(player(0))?;

        game.set_sit_out(player(2), true)?;

        assert_eq!(game.pending_outcome(), Some(&pending));
        assert_eq!(game.project_for(player(0))?, before);
        game.commit_outcome(pending.settlement().identity())?;
        let result = game.project_for(player(0))?.last_result;
        assert!(game.is_sitting_out(player(2))?);
        game.start_hand(game.prepare_start(hand(2))?)?;
        let next = game.project_for(player(0))?;
        assert_eq!(next.last_result, result);
        assert_eq!(next.actor, Some(player(5)));
        assert_eq!(
            next.seats
                .iter()
                .map(|s| (s.seat.value(), s.hand_commitment.value()))
                .collect::<Vec<_>>(),
            [(0, 20), (2, 0), (5, 10)]
        );
    }
    Ok(())
}

#[test]
fn custom_inventory_and_retained_solver_are_unchanged_by_sit_out() -> Result {
    let cap = CirculatingCap::new(1_000_000)?;
    let key = Denominations::new(&[1, 3, 4])?;
    let mut pool = SolverCache::new(cap);
    let lease = pool.lease(&key)?;
    let mut input = RoomSettingsInput::defaults("Custom eligibility")?;
    input.custom = Some(vec![(1, 0), (3, 0), (4, 500)]);
    let settings = RoomSettings::parse(input)?;
    let grants = [0, 2, 5]
        .map(|index| {
            Ok(SeatGrant {
                index,
                participant: Participant::new(player(index), None, ChipAmount::new(2000)?),
                inventory: Some(Inventory::new(&key, &[0, 0, 500], cap)?),
            })
        })
        .into_iter()
        .collect::<Result<Vec<_>>>()?;
    let mut game = NlheGame::new(&settings, &grants, Some(lease))?;
    let before = game.balance(player(2))?;
    let builds = pool.build_count();

    game.set_sit_out(player(2), true)?;

    assert_eq!(game.balance(player(2))?.inventory, before.inventory);
    assert_eq!(game.balance(player(2))?.stack, before.stack);
    assert_eq!(pool.build_count(), builds);
    game.start_hand(game.prepare_start(hand(1))?)?;
    assert_eq!(game.project_for(player(2))?.own_cards.len(), 0);
    Ok(())
}
