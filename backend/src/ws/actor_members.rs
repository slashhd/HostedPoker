use super::{
    SeatView,
    actor::{ActorMember, RoomActor},
    admission::AdmissionError,
    commands::ActorError,
    game::{RoomGame, SeatGrant},
    ownership::{AdmissionRequest, OwnerState},
};
use crate::{auth::AuthError, engine::participants::Participant};

impl<Engine: RoomGame> RoomActor<Engine> {
    pub(super) fn admit_member(
        &mut self,
        request: &AdmissionRequest,
    ) -> Result<bool, AdmissionError> {
        if !request.session.is_valid() {
            return Err(AuthError::Session.into());
        }
        if self.close_intent.is_some() {
            return Err(AdmissionError::Room);
        }
        let player = request.lease.principal().player_id();
        if self.members.contains_key(&player) {
            return Ok(false);
        }
        let index = (0..self.settings.seats().value())
            .find(|index| self.members.values().all(|member| member.index != *index))
            .ok_or(AdmissionError::Full)?;
        let amount = request
            .amount
            .unwrap_or_else(|| self.settings.bounds().starting);
        self.settings
            .chips
            .validate_admission(amount, self.circulating)?;
        let inventory = if self.settings.visuals() {
            Some(self.settings.chips.admit(amount, self.circulating)?)
        } else {
            None
        };
        let circulating = self.circulating.checked_add(amount)?;
        let next_presence_order = self
            .next_presence_order
            .checked_add(1)
            .ok_or(AdmissionError::Unavailable)?;
        let revision = self
            .revision
            .checked_next()
            .map_err(|_| AdmissionError::Unavailable)?;
        self.engine
            .admit(SeatGrant {
                index,
                participant: Participant::new(player, user_id(request.lease.principal()), amount),
                inventory,
            })
            .map_err(|_| AdmissionError::Unavailable)?;
        self.members.insert(
            player,
            ActorMember {
                index,
                admin: false,
                lease: request.lease.clone(),
                presence_order: self.next_presence_order,
            },
        );
        self.circulating = circulating;
        self.next_presence_order = next_presence_order;
        self.revision = revision;
        self.publish().map_err(|_| AdmissionError::Unavailable)?;
        self.publish_transport(crate::protocol::events::ChangeKind::StateChanged);
        Ok(true)
    }

    pub(super) fn publish(&self) -> Result<(), ActorError> {
        let seats = self
            .members
            .iter()
            .map(|(player, member)| {
                let balance = self.engine.balance(*player)?;
                Ok((
                    *player,
                    SeatView {
                        index: member.index,
                        player_id: *player,
                        stack: balance.stack,
                        inventory: balance.inventory,
                        admin: member.admin,
                    },
                ))
            })
            .collect::<Result<_, ActorError>>()?;
        let mut owner = self.room.owner.lock().map_err(|_| ActorError::Invariant)?;
        match &mut owner.state {
            OwnerState::Running {
                seats: published,
                circulating,
                ..
            } => {
                *published = seats;
                *circulating = self.circulating;
                owner.settings = self.settings.clone();
                drop(owner);
                self.room.notify_lobby();
                Ok(())
            }
            OwnerState::Lobby(_) | OwnerState::Stopped | OwnerState::IntentionalClosed { .. } => {
                Err(ActorError::Closed)
            }
        }
    }
}

pub(super) const fn user_id(
    principal: &crate::auth::Principal,
) -> Option<crate::engine::ids::UserId> {
    match principal {
        crate::auth::Principal::Registered { user_id, .. } => Some(*user_id),
        crate::auth::Principal::Guest { .. } => None,
    }
}
