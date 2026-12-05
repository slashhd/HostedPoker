//! Authority-free grace starts only after the final physical seat is released.
use super::{
    RoomIdentity, actor::RoomActor, actor_close::CloseIntent,
    actor_retirement::MembershipRetirement, commands::ActorError, game::RoomGame,
};
use crate::{
    engine::{ids::PlayerId, money::ChipAmount},
    protocol::dto::views::Phase,
};
use std::time::Duration;
use tokio::time::Instant;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct EmptyGeneration(u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct EmptyDeadline {
    pub room: RoomIdentity,
    pub generation: EmptyGeneration,
    pub deadline: Instant,
}

#[derive(Default)]
pub(super) struct EmptyRoom {
    generation: EmptyGeneration,
    pub deadline: Option<EmptyDeadline>,
}

impl<Engine: RoomGame> RoomActor<Engine> {
    pub(super) fn at_rest(&self) -> bool {
        self.turn.is_none()
            && self.engine.current_actor().is_none()
            && !self.settlement_unresolved()
            && matches!(
                self.engine.public_phase(),
                Phase::Waiting {} | Phase::ResultDisplay {}
            )
    }

    pub(super) fn release_final_member(
        &mut self,
        player: PlayerId,
    ) -> Result<MembershipRetirement, ActorError> {
        // All retained seats must be releasable under RoomGame's at-rest contract.
        // No frozen participant can enter this path, including retired participants.
        if !self.at_rest() {
            return Err(ActorError::WouldOrphanRoom);
        }
        let revision = self
            .revision
            .checked_next()
            .map_err(|_| ActorError::Invariant)?;
        let balances = self
            .members
            .keys()
            .map(|player| Ok((*player, self.engine.balance(*player)?)))
            .collect::<Result<Vec<_>, ActorError>>()?;
        let total = balances
            .iter()
            .try_fold(ChipAmount::ZERO, |total, (_, balance)| {
                total
                    .checked_add(balance.stack)
                    .map_err(|_| ActorError::Invariant)
            })?;
        if total != self.circulating {
            return Err(ActorError::Invariant);
        }
        let retirement = self.retire_member_delivery(player)?;
        for (player, expected) in balances {
            let released = self.engine.release(player)?;
            if released.stack != expected.stack || released.inventory != expected.inventory {
                return Err(ActorError::Invariant);
            }
        }
        self.members.clear();
        self.circulating = ChipAmount::ZERO;
        self.revision = revision;
        // Running's empty seat/ingress maps carry no administrator authority.
        // There is no recipient for an empty RoomSnapshot.
        self.publish()?;
        self.arm_empty()?;
        Ok(retirement)
    }

    pub(super) fn arm_empty(&mut self) -> Result<(), ActorError> {
        let generation = EmptyGeneration(
            self.empty
                .generation
                .0
                .checked_add(1)
                .ok_or(ActorError::Invariant)?,
        );
        self.empty = EmptyRoom {
            generation,
            deadline: Some(EmptyDeadline {
                room: self.room.identity,
                generation,
                deadline: self
                    .clock
                    .now()
                    .checked_add(Duration::from_secs(30))
                    .ok_or(ActorError::Invariant)?,
            }),
        };
        Ok(())
    }

    pub(super) fn expire_empty(&mut self, notification: EmptyDeadline) -> Result<(), ActorError> {
        if notification.room != self.room.identity
            || self.empty.deadline != Some(notification)
            || self.clock.now() < notification.deadline
            || !self.members.is_empty()
            || !self.at_rest()
            || self.close_intent.is_some()
        {
            return Ok(());
        }
        let accepted = self
            .revision
            .checked_next()
            .map_err(|_| ActorError::Invariant)?;
        self.close_intent = Some(CloseIntent {
            accepted,
            requester: None,
        });
        self.revision = accepted;
        self.empty.deadline = None;
        Ok(())
    }
}

pub(super) async fn wait_empty(deadline: Option<EmptyDeadline>) {
    match deadline {
        Some(deadline) => tokio::time::sleep_until(deadline.deadline).await,
        None => std::future::pending().await,
    }
}
