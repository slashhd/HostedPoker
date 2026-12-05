use super::{
    SeatView,
    actor::{ActorMember, RoomActor},
    admission::AdmissionError,
    commands::ActorError,
    game::{RoomGame, SeatGrant},
    ownership::{AdmissionRequest, OwnerState},
};
use crate::{auth::AuthError, engine::participants::Participant};

#[derive(Debug, thiserror::Error)]
pub(super) enum MemberAdmissionError {
    #[error(transparent)]
    Rejected(#[from] AdmissionError),
    #[error(transparent)]
    Fatal(#[from] ActorError),
}

impl From<super::handle::Member> for ActorMember {
    fn from(member: super::handle::Member) -> Self {
        Self {
            active: true,
            deliveries: super::actor_retirement::MemberDeliveries::default(),
            ingress: member.ingress,
            index: member.seat.index,
            admin: member.seat.admin,
            lease: member.lease,
            presence_order: member.presence_order,
        }
    }
}

impl<Engine: RoomGame> RoomActor<Engine> {
    pub(super) fn admit_member(
        &mut self,
        request: &AdmissionRequest,
    ) -> Result<bool, MemberAdmissionError> {
        if !request.session.is_valid() {
            return Err(AdmissionError::from(AuthError::Session).into());
        }
        if self.close_intent.is_some() {
            return Err(AdmissionError::Room.into());
        }
        self.room
            .owner
            .lock()
            .map_err(|_| ActorError::Invariant)?
            .access
            .check(&request.access)?;
        let player = request.lease.principal().player_id();
        if self
            .members
            .get(&player)
            .is_some_and(|member| member.active)
        {
            return Ok(false);
        }
        let next_presence_order = self
            .next_presence_order
            .checked_add(1)
            .ok_or(AdmissionError::Unavailable)?;
        let revision = self
            .revision
            .checked_next()
            .map_err(|_| AdmissionError::Unavailable)?;
        if self.members.contains_key(&player) {
            self.reactivate_member(player)?;
            self.next_presence_order = next_presence_order;
            self.empty.deadline = None;
            self.revision = revision;
            self.publish()?;
            self.publish_transport(crate::protocol::events::ChangeKind::StateChanged);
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
            .validate_admission(amount, self.circulating)
            .map_err(AdmissionError::from)?;
        let inventory = if self.settings.visuals() {
            Some(
                self.settings
                    .chips
                    .admit(amount, self.circulating)
                    .map_err(AdmissionError::from)?,
            )
        } else {
            None
        };
        let circulating = self
            .circulating
            .checked_add(amount)
            .map_err(AdmissionError::from)?;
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
                active: true,
                deliveries: super::actor_retirement::MemberDeliveries::default(),
                ingress: super::ingress::IngressGate::new(
                    self.room.identity,
                    player,
                    self.next_presence_order,
                ),
                index,
                admin: self.members.values().all(|member| !member.active),
                lease: request.lease.clone(),
                presence_order: self.next_presence_order,
            },
        );
        self.circulating = circulating;
        self.empty.deadline = None;
        self.next_presence_order = next_presence_order;
        self.revision = revision;
        // After engine admission, publication failure must tear down the owner;
        // a recoverable rejection would retain an unpublished seat and lease.
        self.publish()?;
        self.publish_transport(crate::protocol::events::ChangeKind::StateChanged);
        Ok(true)
    }

    fn reactivate_member(
        &mut self,
        player: crate::engine::ids::PlayerId,
    ) -> Result<(), MemberAdmissionError> {
        if !self.settlement_unresolved() {
            return Err(AdmissionError::Room.into());
        }
        let admin = self.members.values().all(|member| !member.active);
        self.engine
            .set_sit_out(player, true)
            .map_err(ActorError::from)?;
        let member = self.members.get_mut(&player).ok_or(ActorError::Invariant)?;
        member.active = true;
        member.admin = admin;
        // Replace the sealed gate; retained chronology and accounting do not restart.
        member.ingress =
            super::ingress::IngressGate::new(self.room.identity, player, self.next_presence_order);
        Ok(())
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
                ingress,
                ..
            } => {
                *published = seats;
                *ingress = self
                    .members
                    .iter()
                    .filter(|(_, member)| member.active)
                    .map(|(player, member)| (*player, std::sync::Arc::clone(&member.ingress)))
                    .collect();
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
