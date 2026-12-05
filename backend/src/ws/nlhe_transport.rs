//! NLHE wire adapter over the engine's recipient allowlist.

use super::{
    commands::{ActorError, Snapshot},
    nlhe::{NlheAction, NlheGame},
    transport::{RoomFacts, TransportAdapter},
};
use crate::{
    engine::{
        money::{ChipAmount, Counter},
        nlhe::{betting::Action, view::PlayerView},
    },
    protocol::{
        dto::{
            PlayerAction, counts,
            scalars::UnixMillis,
            settings::{self, ChipMode, TurnTimer},
            views::{RoomSnapshot, TurnView},
        },
        nlhe::encode_view,
    },
};
use std::time::{SystemTime, UNIX_EPOCH};

/// Production NLHE adaptation; the actor supplies identity and room metadata.
#[derive(Debug)]
pub struct NlheTransport;

impl TransportAdapter<NlheGame> for NlheTransport {
    fn decode(action: PlayerAction, view: PlayerView) -> Result<NlheAction, ActorError> {
        let (action, payment) = match action {
            PlayerAction::Fold {} => (Action::Fold, None),
            PlayerAction::Check {} => (Action::Check, None),
            PlayerAction::Call { payment_selection } => (Action::Call, payment_selection),
            PlayerAction::Bet {
                to_amount,
                payment_selection,
            } => (Action::BetTo(to_amount.0), payment_selection),
            PlayerAction::Raise {
                to_amount,
                payment_selection,
            } => (Action::RaiseTo(to_amount.0), payment_selection),
            PlayerAction::AllIn { payment_selection } => (Action::AllIn, payment_selection),
        };
        let selection = payment
            .map(|payment| {
                let inventory = view
                    .seats
                    .iter()
                    .find(|seat| seat.player_id == view.recipient)
                    .and_then(|seat| seat.inventory.as_ref())
                    .ok_or(crate::engine::errors::EngineError::IllegalAction)?;
                let mut counts = vec![0; inventory.counts().len()];
                let mut seen = std::collections::BTreeSet::new();
                for selected in payment {
                    let denomination = selected.denomination.0.value();
                    if !seen.insert(denomination) {
                        return Err(crate::engine::errors::EngineError::IllegalAction);
                    }
                    let index = inventory
                        .denominations()
                        .values()
                        .iter()
                        .position(|value| *value == denomination)
                        .ok_or(crate::engine::errors::EngineError::IllegalAction)?;
                    *counts
                        .get_mut(index)
                        .ok_or(crate::engine::errors::EngineError::IllegalAction)? =
                        u32::from(selected.count);
                }
                Ok::<_, crate::engine::errors::EngineError>(counts)
            })
            .transpose()?;
        Ok(NlheAction { action, selection })
    }

    fn project(
        snapshot: Snapshot<PlayerView>,
        facts: &RoomFacts,
    ) -> Result<RoomSnapshot, ActorError> {
        let view = encode_view(snapshot.view, &facts.seats).map_err(|_| ActorError::Invariant)?;
        let server_time = now()?;
        let turn = snapshot
            .turn
            .map(|turn| {
                let remaining = turn
                    .deadline
                    .saturating_duration_since(tokio::time::Instant::now())
                    .as_millis();
                let deadline = server_time
                    .0
                    .value()
                    .checked_add(u64::try_from(remaining).map_err(|_| ActorError::Invariant)?)
                    .ok_or(ActorError::Invariant)?;
                Ok::<_, ActorError>(TurnView {
                    turn_id: turn.id.into(),
                    player_id: turn.player.into(),
                    deadline: Counter::new(deadline).into(),
                })
            })
            .transpose()?;
        Ok(RoomSnapshot {
            room_id: snapshot.room.room_id.into(),
            incarnation_id: snapshot.room.incarnation_id.into(),
            revision: snapshot.revision.into(),
            settings: settings(&facts.settings)?,
            access: facts.access.clone(),
            admin_id: facts.admin.into(),
            seats: view.seats,
            board: view.board,
            pots: view.pots,
            pot_inventory: view.pot_inventory,
            phase: view.phase,
            hand_id: view.hand_id,
            blinds: view.blinds,
            turn,
            server_time,
            recipient: view.recipient,
            showdown_reveals: view.showdown_reveals,
            settlement: view.settlement,
            last_result: view.last_result,
            result_hold: None,
            movements: Vec::new(),
        })
    }
}

pub(super) fn now() -> Result<UnixMillis, ActorError> {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| ActorError::Invariant)?
        .as_millis();
    Ok(Counter::new(u64::try_from(millis).map_err(|_| ActorError::Invariant)?).into())
}

pub(super) fn settings(
    room: &super::settings::RoomSettings,
) -> Result<settings::RoomSettings, ActorError> {
    let bounds = room.bounds();
    let chip_mode = if !room.visuals() {
        ChipMode::Numeric {}
    } else if room.custom.is_some() {
        let inventory = room
            .chips
            .admit(bounds.starting, ChipAmount::ZERO)
            .map_err(|_| ActorError::Invariant)?;
        let starting_inventory = inventory
            .denominations()
            .values()
            .iter()
            .zip(inventory.counts())
            .map(|(amount, count)| {
                Ok(settings::ChipSelection {
                    denomination: ChipAmount::new(*amount)
                        .map_err(|_| ActorError::Invariant)?
                        .into(),
                    count: counts::ChipCount::try_from(*count)
                        .map_err(|_| ActorError::Invariant)?,
                })
            })
            .collect::<Result<_, ActorError>>()?;
        ChipMode::Custom { starting_inventory }
    } else {
        ChipMode::Automatic {}
    };
    let timer = match room.timer_seconds() {
        15 => TurnTimer::Seconds15 {},
        30 => TurnTimer::Seconds30 {},
        60 => TurnTimer::Seconds60 {},
        seconds => TurnTimer::Custom { seconds },
    };
    Ok(settings::RoomSettings {
        name: room.name().to_owned(),
        seats: counts::SeatCount::try_from(room.seats().value())
            .map_err(|_| ActorError::Invariant)?,
        small_blind: bounds.small_blind.into(),
        big_blind: bounds.big_blind.into(),
        starting_stack: bounds.starting.into(),
        min_buy_in: bounds.minimum.into(),
        max_buy_in: bounds.maximum.into(),
        timer,
        chip_mode,
        visuals_enabled: room.visuals(),
    })
}
