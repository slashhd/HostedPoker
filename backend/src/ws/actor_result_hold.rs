//! Durable result timing and votes belong to the room, never the poker engine.
use super::{actor::RoomActor, commands::ActorError, game::RoomGame};
use crate::{
    auth::SessionLease,
    engine::{
        errors::EngineError,
        ids::{HandId, PlayerId},
        money::{Counter, Revision},
        outcome::GameOutcome,
    },
    protocol::{dto::views::ResultHoldView, events::ChangeKind},
};
use std::collections::BTreeSet;
use tokio::time::Instant;

pub(super) struct ResultHold {
    hand: HandId,
    pub deadline: Instant,
    wire_deadline: crate::protocol::dto::scalars::UnixMillis,
    eligible: BTreeSet<PlayerId>,
    voted: BTreeSet<PlayerId>,
}

impl ResultHold {
    pub(super) fn view(&self, recipient: PlayerId) -> Result<ResultHoldView, ActorError> {
        Ok(ResultHoldView {
            hand_id: self.hand.into(),
            deadline: self.wire_deadline,
            required_votes: u32::try_from(self.eligible.len())
                .map_err(|_| ActorError::Invariant)?
                .try_into()
                .map_err(|_| ActorError::Invariant)?,
            voted_player_ids: self.voted.iter().copied().map(Into::into).collect(),
            can_vote: self.eligible.contains(&recipient) && !self.voted.contains(&recipient),
        })
    }
}

impl<Engine: RoomGame> RoomActor<Engine> {
    pub(super) fn prepare_result_hold(&self) -> Result<Option<ResultHold>, ActorError> {
        if self.settlement_clock.is_none() {
            return Ok(None);
        }
        let outcome = self
            .engine
            .pending_outcome()
            .ok_or(ActorError::Invariant)?
            .settlement();
        let eligible: BTreeSet<_> = outcome
            .start()
            .participants()
            .iter()
            .map(|participant| participant.player_id())
            .filter(|player| self.members.get(player).is_some_and(|member| member.active))
            .collect();
        if eligible.is_empty() {
            return Ok(None);
        }
        let seconds = self.settings.timer_seconds();
        let deadline =
            super::clock::deadline(self.clock.now(), seconds).ok_or(ActorError::Invariant)?;
        let wire_deadline = super::nlhe_transport::now()?
            .0
            .value()
            .checked_add(
                u64::from(seconds)
                    .checked_mul(1000)
                    .ok_or(ActorError::Invariant)?,
            )
            .ok_or(ActorError::Invariant)?;
        Ok(Some(ResultHold {
            hand: outcome.identity().hand_id(),
            deadline,
            wire_deadline: Counter::new(wire_deadline).into(),
            eligible,
            voted: BTreeSet::new(),
        }))
    }

    pub(super) fn expire_result_hold(&mut self) -> Result<(), ActorError> {
        if self
            .result_hold
            .as_ref()
            .is_some_and(|hold| self.clock.now() >= hold.deadline)
        {
            let revision = self
                .revision
                .checked_next()
                .map_err(|_| ActorError::Invariant)?;
            self.result_hold = None;
            self.revision = revision;
            self.publish_transport(ChangeKind::StateChanged);
        }
        Ok(())
    }

    pub(super) fn skip_result(
        &mut self,
        session: &SessionLease,
        hand: HandId,
    ) -> Result<Revision, ActorError> {
        let player = self.authorize(session)?;
        self.check_close_intent()?;
        self.expire_result_hold()?;
        let hold = self.result_hold.as_mut().ok_or(ActorError::Stale)?;
        if hold.hand != hand {
            return Err(ActorError::Stale);
        }
        if !hold.eligible.contains(&player) {
            return Err(ActorError::Forbidden);
        }
        if hold.voted.contains(&player) {
            return Ok(self.revision);
        }
        let revision = self
            .revision
            .checked_next()
            .map_err(|_| ActorError::Invariant)?;
        hold.voted.insert(player);
        if hold.voted == hold.eligible {
            self.result_hold = None;
        }
        self.revision = revision;
        self.publish_transport(ChangeKind::StateChanged);
        Ok(revision)
    }

    // The caller publishes the departure's single membership revision.
    pub(super) fn retire_result_voter(&mut self, player: PlayerId) {
        if let Some(hold) = &mut self.result_hold {
            hold.eligible.remove(&player);
            hold.voted.remove(&player);
            if hold.voted == hold.eligible {
                self.result_hold = None;
            }
        }
    }

    pub(super) fn check_result_hold(&mut self) -> Result<(), ActorError> {
        self.expire_result_hold()?;
        if self.result_hold.is_some() {
            return Err(EngineError::IllegalAction.into());
        }
        Ok(())
    }
}

pub(super) async fn wait_result_hold(deadline: Option<Instant>) {
    match deadline {
        Some(deadline) => tokio::time::sleep_until(deadline).await,
        None => std::future::pending().await,
    }
}
