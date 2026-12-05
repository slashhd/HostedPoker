use super::{
    PreparedSettings, SeatView,
    actor::RoomActor,
    actor_members::user_id,
    commands::ActorError,
    game::{RoomGame, SeatGrant},
    ownership::OwnerState,
};
use crate::{
    auth::SessionLease,
    engine::{
        errors::EngineError,
        money::{ChipAmount, Revision},
        participants::Participant,
    },
    protocol::{dto::views::Phase, events::ChangeKind},
};
use std::collections::BTreeMap;

impl<Engine: RoomGame> RoomActor<Engine> {
    pub(super) fn check_settings(&self, session: &SessionLease) -> Result<(), ActorError> {
        self.authorize_admin(session)?;
        self.check_close_intent()?;
        if self.settlement_unresolved() {
            return Err(ActorError::Settling);
        }
        if self.members.len() != 1
            || self.hand.is_some()
            || self.turn.is_some()
            || self.engine.current_actor().is_some()
        {
            return Err(EngineError::IllegalAction.into());
        }
        match self.engine.public_phase() {
            Phase::Waiting {} => Ok(()),
            Phase::Preflop {}
            | Phase::Flop {}
            | Phase::Turn {}
            | Phase::River {}
            | Phase::Settling {}
            | Phase::ResultDisplay {}
            | Phase::Paused {}
            | Phase::PersistenceFailed {}
            | Phase::Closed {} => Err(EngineError::IllegalAction.into()),
        }
    }

    pub(super) fn replace_settings(
        &mut self,
        session: &SessionLease,
        prepared: PreparedSettings<Engine>,
    ) -> Result<Revision, ActorError> {
        self.check_settings(session)?;
        let player = session.principal().player_id();
        let member = self.members.get(&player).ok_or(ActorError::Invariant)?;
        let (settings, factory, access) = prepared.into_parts();
        if member.index >= settings.seats().value() {
            return Err(EngineError::IllegalAction.into());
        }
        let amount = settings.bounds().starting;
        settings
            .chips
            .validate_admission(amount, ChipAmount::ZERO)
            .map_err(|_| ActorError::Invariant)?;
        let inventory = if settings.visuals() {
            Some(
                settings
                    .chips
                    .admit(amount, ChipAmount::ZERO)
                    .map_err(|_| ActorError::Invariant)?,
            )
        } else {
            None
        };
        let grant = SeatGrant {
            index: member.index,
            participant: Participant::new(player, user_id(member.lease.principal()), amount),
            inventory,
        };
        let revision = self
            .revision
            .checked_next()
            .map_err(|_| ActorError::Invariant)?;
        let sit_out = self.engine.is_sitting_out(player)?;
        let mut engine = factory(&settings, std::slice::from_ref(&grant))?;
        engine.set_sit_out(player, sit_out)?;
        if engine.pending_outcome().is_some()
            || engine.settlement_planning()
            || engine.current_actor().is_some()
            || !matches!(engine.public_phase(), Phase::Waiting {})
        {
            return Err(ActorError::Invariant);
        }
        let balance = engine.balance(player)?;
        if balance.stack != amount || balance.inventory != grant.inventory {
            return Err(ActorError::Invariant);
        }
        let seats = BTreeMap::from([(
            player,
            SeatView {
                index: member.index,
                player_id: player,
                stack: amount,
                inventory: balance.inventory,
                admin: member.admin,
            },
        )]);
        let published_settings = settings.clone();
        let previous = {
            let mut owner = self.room.owner.lock().map_err(|_| ActorError::Invariant)?;
            match &mut owner.state {
                OwnerState::Running {
                    seats: published,
                    circulating,
                    ..
                } => {
                    let previous = std::mem::replace(&mut self.engine, engine);
                    self.settings = settings;
                    self.circulating = amount;
                    self.revision = revision;
                    *published = seats;
                    *circulating = amount;
                    owner.settings = published_settings;
                    if let Some(access) = access {
                        owner.access.apply(access);
                    }
                    previous
                }
                OwnerState::Lobby(_)
                | OwnerState::Stopped
                | OwnerState::IntentionalClosed { .. } => return Err(ActorError::Closed),
            }
        };
        drop(previous);
        self.room.notify_lobby();
        self.publish_transport(ChangeKind::StateChanged);
        Ok(revision)
    }
}
