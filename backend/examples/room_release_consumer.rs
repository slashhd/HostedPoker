//! Public engine release proof; fixture commit demonstrates ordering, not DB durability.

use openholdem_backend::{
    engine::{
        chips::{ChipConfig, CirculatingCap, Inventory},
        errors::EngineError,
        ids::{HandId, PlayerId},
        money::ChipAmount,
        nlhe::betting::Action,
        outcome::GameOutcome,
        participants::Participant,
        traits::GameEngine,
    },
    ws::{
        game::{RoomGame, SeatGrant},
        nlhe::{NlheAction, NlheGame},
        settings::{RoomSettings, RoomSettingsInput},
    },
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for physical in [false, true] {
        let mut input = RoomSettingsInput::defaults("Public release consumer")?;
        input.visuals = physical;
        let settings = RoomSettings::parse(input)?;
        let chips = ChipConfig::automatic(settings.bounds(), CirculatingCap::new(1_000_000)?)?;
        let grants = [0, 2, 5]
            .map(|index| grant(index, &chips, physical))
            .into_iter()
            .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
        let mut game = NlheGame::new(&settings, &grants, None)?;
        let before = game.project_for(player(0))?;
        assert_eq!(
            game.release(player(4)).err(),
            Some(EngineError::UnknownParticipant(player(4)))
        );
        assert_eq!(game.project_for(player(0))?, before);
        game.start_hand(game.prepare_start(hand(1))?)?;
        let active = game.project_for(player(0))?;
        assert_eq!(
            active
                .seats
                .iter()
                .map(|seat| seat.hand_commitment.value())
                .collect::<Vec<_>>(),
            [0, 10, 20]
        );
        assert_eq!(
            game.release(player(2)).err(),
            Some(EngineError::HandInProgress)
        );
        assert_eq!(game.project_for(player(0))?, active);
        while let Some(actor) = game.current_actor() {
            game.apply_action(
                actor,
                NlheAction {
                    action: Action::Fold,
                    selection: None,
                },
            )?;
        }
        let pending = game
            .pending_outcome()
            .cloned()
            .ok_or("missing pending outcome")?;
        let identity = pending.settlement().identity();
        assert_eq!(
            game.release(player(2)).err(),
            Some(EngineError::HandInProgress)
        );
        assert_eq!(game.pending_outcome(), Some(&pending));
        game.commit_outcome(identity)?;
        let mut expected = game.project_for(player(0))?;
        let result = expected.last_result.clone().ok_or("missing result")?;
        let balance = game.balance(player(2))?;
        expected.seats.retain(|seat| seat.player_id != player(2));

        let released = RoomGame::release(&mut game, player(2))?;

        assert_eq!(released.stack.value(), 1990);
        assert_eq!(released.stack, balance.stack);
        assert_eq!(released.inventory, balance.inventory);
        assert_eq!(game.project_for(player(0))?, expected);
        assert_eq!(result.players.len(), 3);
        game.start_hand(game.prepare_start(hand(2))?)?;
        let next = game.project_for(player(0))?;
        assert_eq!(next.last_result, Some(result));
        assert_eq!(next.actor, Some(player(5)));
        let anchors = next
            .seats
            .iter()
            .map(|seat| (seat.seat.value(), seat.hand_commitment.value()))
            .collect::<Vec<_>>();
        assert_eq!(anchors, [(0, 20), (5, 10)]);
        println!(
            "physical={physical} released={} inventory={:?}; retained_result_players=3; prior_button=0 prior_BB=5 -> next_button_SB=5 next_BB=0; unknown/playing/pending rejected unchanged",
            released.stack.value(),
            released.inventory.as_ref().map(Inventory::counts)
        );
        drop((game, grants, chips, settings));
        println!("owned game, grants, chip configuration and solver resources dropped");
    }
    Ok(())
}

fn grant(
    index: u32,
    chips: &ChipConfig,
    physical: bool,
) -> Result<SeatGrant, Box<dyn std::error::Error>> {
    Ok(SeatGrant {
        index,
        participant: Participant::new(player(index), None, ChipAmount::new(2000)?),
        inventory: physical
            .then(|| chips.admit(ChipAmount::new(2000)?, ChipAmount::ZERO))
            .transpose()?,
    })
}

fn player(index: u32) -> PlayerId {
    PlayerId::from_uuid(uuid::Uuid::from_u128(u128::from(index) + 1))
}

const fn hand(index: u128) -> HandId {
    HandId::from_uuid(uuid::Uuid::from_u128(index))
}
