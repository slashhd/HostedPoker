use super::{
    SeatView,
    actor::RoomActor,
    commands::{ActorError, DepartureReceipt},
    game::RoomGame,
    ownership::OwnerState,
};
use crate::{
    auth::SessionLease,
    engine::{errors::EngineError, ids::PlayerId},
    protocol::{dto::views::Phase, events::ChangeKind},
};
use std::{collections::BTreeMap, sync::Arc};
use tokio::sync::oneshot;

#[cfg(test)]
#[path = "actor_departure_auth_tests.rs"]
mod auth_tests;

impl<Engine: RoomGame> RoomActor<Engine> {
    pub(super) fn depart(
        &mut self,
        session: &SessionLease,
        reply: oneshot::Sender<Result<DepartureReceipt, ActorError>>,
    ) -> Result<(), ActorError> {
        let player = match self.check_departure(session) {
            Ok(player) => player,
            Err(error) => {
                drop(reply.send(Err(error)));
                return Ok(());
            }
        };
        let receipt = self.release_member(player)?;
        drop(reply.send(Ok(receipt)));
        Ok(())
    }

    fn check_departure(&self, session: &SessionLease) -> Result<PlayerId, ActorError> {
        let player = self.authorize(session)?;
        self.check_close_intent()?;
        if self.engine.pending_outcome().is_some() {
            return Err(ActorError::Settling);
        }
        if self.turn.is_some() || self.engine.current_actor().is_some() {
            return Err(EngineError::HandInProgress.into());
        }
        match self.engine.public_phase() {
            Phase::Waiting {} | Phase::ResultDisplay {} => {}
            Phase::Preflop {}
            | Phase::Flop {}
            | Phase::Turn {}
            | Phase::River {}
            | Phase::Settling {}
            | Phase::Paused {}
            | Phase::PersistenceFailed {}
            | Phase::Closed {} => return Err(EngineError::HandInProgress.into()),
        }
        if self.members.len() == 1 {
            return Err(ActorError::WouldOrphanRoom);
        }
        Ok(player)
    }

    fn release_member(&mut self, player: PlayerId) -> Result<DepartureReceipt, ActorError> {
        self.subscribers
            .retain(|sink| sink.upgrade().is_some_and(|sink| sink.is_open()));
        let incumbent = self.members.iter().filter(|(_, member)| member.admin);
        let mut admins = incumbent.map(|(player, _)| *player);
        let current_admin = admins.next().ok_or(ActorError::Invariant)?;
        if admins.next().is_some() {
            return Err(ActorError::Invariant);
        }
        let admin = if current_admin == player {
            self.successor(player).ok_or(ActorError::Invariant)?
        } else {
            current_admin
        };
        let revision = self
            .revision
            .checked_next()
            .map_err(|_| ActorError::Invariant)?;
        let expected = self.engine.balance(player)?;
        let circulating = self
            .circulating
            .checked_sub(expected.stack)
            .map_err(|_| ActorError::Invariant)?;
        let seats = self
            .members
            .iter()
            .filter(|(id, _)| **id != player)
            .map(|(id, member)| {
                let balance = self.engine.balance(*id)?;
                Ok((
                    *id,
                    SeatView {
                        index: member.index,
                        player_id: *id,
                        stack: balance.stack,
                        inventory: balance.inventory,
                        admin: *id == admin,
                    },
                ))
            })
            .collect::<Result<BTreeMap<_, _>, ActorError>>()?;
        let room = Arc::clone(&self.room);
        let mut owner = room.owner.lock().map_err(|_| ActorError::Invariant)?;
        let OwnerState::Running {
            seats: published,
            circulating: published_total,
            ..
        } = &mut owner.state
        else {
            return Err(ActorError::Closed);
        };
        let released_balance = self.engine.release(player)?;
        if released_balance.stack != expected.stack
            || released_balance.inventory != expected.inventory
        {
            return Err(ActorError::Invariant);
        }
        let removed = self.members.remove(&player).ok_or(ActorError::Invariant)?;
        for (id, member) in &mut self.members {
            member.admin = *id == admin;
        }
        self.circulating = circulating;
        self.revision = revision;
        *published = seats;
        *published_total = circulating;
        drop(owner);
        self.publish_departure_transport()?;
        self.room.notify_lobby();
        drop(removed);
        Ok(DepartureReceipt {
            revision,
            admin,
            released_balance,
        })
    }

    fn publish_departure_transport(&self) -> Result<(), ActorError> {
        let mut updates = Vec::new();
        for sink in self.subscribers.iter().filter_map(std::sync::Weak::upgrade) {
            if !sink.is_open() {
                continue;
            }
            if self
                .members
                .contains_key(&sink.session.principal().player_id())
            {
                match self.wire_snapshot(&sink.session) {
                    Ok(snapshot) => updates.push((sink, snapshot)),
                    Err(ActorError::Forbidden) => sink.close(),
                    Err(
                        error @ (ActorError::Busy
                        | ActorError::Closed
                        | ActorError::Stale
                        | ActorError::Settling
                        | ActorError::Paused
                        | ActorError::WouldOrphanRoom
                        | ActorError::Invariant
                        | ActorError::Engine(_)),
                    ) => return Err(error),
                }
            } else {
                sink.close();
            }
        }
        for (sink, snapshot) in updates {
            sink.push(&crate::protocol::events::ServerMessage::RoomUpdated {
                protocol_version: crate::protocol::dto::counts::V1,
                change_kind: ChangeKind::StateChanged,
                snapshot,
            });
        }
        Ok(())
    }
}
