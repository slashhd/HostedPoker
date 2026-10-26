use super::{
    actor::RoomActor,
    clock::deadline,
    commands::{ActionContext, ActorError, Message, Snapshot, SystemCommand, Turn},
    game::RoomGame,
    settlement_port::SettlementRequest,
};
use crate::protocol::events::ChangeKind;
use crate::{
    auth::SessionLease,
    engine::{
        ids::{HandId, PlayerId, TurnId},
        money::Revision,
        outcome::GameOutcome,
    },
};
use rand::TryRngCore;
use tokio::sync::oneshot;
use uuid::Uuid;

#[derive(Clone, Copy)]
struct Transition {
    revision: Revision,
    generation: u64,
    id: TurnId,
    deadline: tokio::time::Instant,
}

impl<Engine: RoomGame> RoomActor<Engine> {
    pub(super) fn dispatch(&mut self, message: Message<Engine>) -> Result<(), ActorError> {
        match message {
            Message::Close(session, reply) => {
                drop(reply.send(self.request_close(&session, None)));
            }
            Message::Depart { session, reply } => self.depart(&session, reply)?,
            Message::CheckSettings(session, reply) => {
                drop(reply.send(self.check_settings(&session)));
            }
            Message::ReplaceSettings {
                session,
                prepared,
                reply,
            } => {
                drop(reply.send(self.replace_settings(&session, prepared)));
            }
            Message::PublicSummary(request) => {
                let result = if request.session.is_valid() {
                    Ok(super::lobby::PublicRoomObservation {
                        occupied: self.members.len(),
                        phase: self.public_phase(),
                        settings: self.settings.clone(),
                    })
                } else {
                    Err(crate::auth::AuthError::Session.into())
                };
                drop(request.reply.send(result));
            }
            Message::Start(session, reply) => {
                drop(reply.send(self.start(&session)));
            }
            Message::Admin {
                session,
                command,
                reply,
            } => {
                drop(reply.send(self.administer(&session, command)));
            }
            Message::Action {
                session,
                context,
                action,
                reply,
            } => {
                drop(reply.send(self.action(&session, (context, action))));
            }
            Message::Snapshot(session, reply) => {
                drop(reply.send(self.snapshot(&session)));
            }
            Message::Admit(request) => {
                let result = self.admit_member(&request);
                drop(request.reply.send(result));
            }
            Message::System(command) => self.system(command)?,
            Message::Wire(request) => self.wire(request),
        }
        Ok(())
    }

    pub(super) fn authorize(&self, session: &SessionLease) -> Result<PlayerId, ActorError> {
        let player = session.principal().player_id();
        if !session.is_valid()
            || !self
                .members
                .get(&player)
                .is_some_and(|member| member.lease.principal() == session.principal())
        {
            return Err(ActorError::Forbidden);
        }
        Ok(player)
    }

    pub(super) fn start(&mut self, session: &SessionLease) -> Result<Revision, ActorError> {
        self.authorize_admin(session)?;
        self.check_start_control()?;
        let transition = self.prepare_transition()?;
        let hand = HandId::from_uuid(fresh_uuid()?);
        let start = self.engine.prepare_start(hand)?;
        self.engine.start_hand(start)?;
        self.hand = Some(hand);
        self.finish_transition(transition, ChangeKind::HandStarted)?;
        Ok(self.revision)
    }

    pub(super) fn action(
        &mut self,
        session: &SessionLease,
        request: (ActionContext, Engine::Action),
    ) -> Result<Revision, ActorError> {
        let player = self.authorize(session)?;
        let (context, action) = request;
        if context.room != self.room.identity {
            return Err(ActorError::Stale);
        }
        if let Some(turn) = self.turn
            && self.clock.now() >= turn.deadline
        {
            self.system(SystemCommand::Timeout(turn))?;
            return Err(ActorError::Stale);
        }
        if self.engine.pending_outcome().is_some() {
            return Err(ActorError::Settling);
        }
        let turn = self.turn.ok_or(ActorError::Stale)?;
        if (context.revision, context.hand, context.turn) != (self.revision, turn.hand, turn.id) {
            return Err(ActorError::Stale);
        }
        let transition = self.prepare_transition()?;
        self.engine.apply_action(player, action)?;
        self.finish_transition(transition, ChangeKind::StateChanged)?;
        Ok(self.revision)
    }

    pub(super) fn system(&mut self, command: SystemCommand) -> Result<(), ActorError> {
        match command {
            SystemCommand::Timeout(notification) => {
                if self.turn != Some(notification) || self.clock.now() < notification.deadline {
                    return Ok(());
                }
                let transition = self.prepare_transition()?;
                let legal = self.engine.legal_actions(notification.player)?;
                self.engine
                    .apply_action(notification.player, Engine::timeout_action(legal))?;
                self.finish_transition(transition, ChangeKind::StateChanged)?;
            }
            SystemCommand::Storage { expected, received } => {
                if expected != received
                    || self
                        .engine
                        .pending_outcome()
                        .map(|outcome| outcome.settlement().identity())
                        != Some(expected)
                {
                    return Ok(());
                }
                let transition = self.prepare_transition()?;
                self.engine.commit_outcome(received)?;
                self.committed_control();
                self.finish_transition(transition, ChangeKind::HandCompleted)?;
            }
        }
        Ok(())
    }

    pub(super) fn snapshot(
        &self,
        session: &SessionLease,
    ) -> Result<Snapshot<Engine::View>, ActorError> {
        let player = self.authorize(session)?;
        Ok(Snapshot {
            room: self.room.identity,
            revision: self.revision,
            turn: self.turn,
            settling: self.engine.pending_outcome().is_some(),
            phase: self.public_phase(),
            view: self.engine.project_for(player)?,
        })
    }

    fn prepare_transition(&self) -> Result<Transition, ActorError> {
        Ok(Transition {
            revision: self
                .revision
                .checked_next()
                .map_err(|_| ActorError::Invariant)?,
            generation: self
                .generation
                .checked_add(1)
                .ok_or(ActorError::Invariant)?,
            id: TurnId::from_uuid(fresh_uuid()?),
            deadline: deadline(self.clock.now(), self.settings.timer_seconds())
                .ok_or(ActorError::Invariant)?,
        })
    }

    fn finish_transition(
        &mut self,
        transition: Transition,
        kind: ChangeKind,
    ) -> Result<(), ActorError> {
        self.revision = transition.revision;
        self.generation = transition.generation;
        self.turn = match self.engine.current_actor() {
            Some(player) => Some(Turn {
                hand: self.hand.ok_or(ActorError::Invariant)?,
                id: transition.id,
                generation: transition.generation,
                player,
                deadline: transition.deadline,
            }),
            None => None,
        };
        self.publish()?;
        self.publish_transport(kind);
        if let Some(outcome) = self.engine.pending_outcome() {
            let outcome = outcome.settlement();
            if self.submitted != Some(outcome.identity()) {
                let (reply, receiver) = oneshot::channel();
                let identity = outcome.identity();
                match self.settlements.try_send(SettlementRequest {
                    outcome: outcome.clone(),
                    reply,
                }) {
                    Ok(()) => self.receipt = Some((identity, receiver)),
                    Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => {}
                    Err(tokio::sync::mpsc::error::TrySendError::Full(_)) => {
                        return Err(ActorError::Invariant);
                    }
                }
                self.submitted = Some(identity);
            }
        }
        Ok(())
    }
}

fn fresh_uuid() -> Result<Uuid, ActorError> {
    let mut bytes = [0; 16];
    rand::rngs::OsRng
        .try_fill_bytes(&mut bytes)
        .map_err(|_| ActorError::Invariant)?;
    Ok(Uuid::from_bytes(bytes))
}
