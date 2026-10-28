use super::{actor::RoomActor, commands::ActorError, game::RoomGame};
use crate::{
    auth::SessionLease,
    engine::money::Revision,
    protocol::{dto::views::Phase, events::ChangeKind},
};

pub(super) enum Control {
    Running,
    PauseRequested,
    Paused,
}

#[derive(Clone, Copy)]
pub(super) enum AdminCommand {
    Pause,
    Resume,
}

impl<Engine: RoomGame> RoomActor<Engine> {
    pub(super) fn authorize_admin(&self, session: &SessionLease) -> Result<(), ActorError> {
        let player = self.authorize(session)?;
        if !self.members.get(&player).is_some_and(|member| member.admin) {
            return Err(ActorError::Forbidden);
        }
        Ok(())
    }

    pub(super) fn public_phase(&self) -> Phase {
        if self.settlement.failed().is_some() {
            return Phase::PersistenceFailed {};
        }
        if self.engine.pending_outcome().is_some() {
            return Phase::Settling {};
        }
        match self.control {
            Control::Paused => Phase::Paused {},
            Control::Running | Control::PauseRequested => self.engine.public_phase(),
        }
    }

    pub(super) fn between_hands(&self) -> bool {
        match self.engine.public_phase() {
            Phase::Waiting {} | Phase::ResultDisplay {} | Phase::Paused {} => true,
            Phase::Preflop {}
            | Phase::Flop {}
            | Phase::Turn {}
            | Phase::River {}
            | Phase::Settling {}
            | Phase::PersistenceFailed {}
            | Phase::Closed {} => false,
        }
    }

    pub(super) fn check_start_control(&self) -> Result<(), ActorError> {
        self.check_close_intent()?;
        if self.engine.pending_outcome().is_some() {
            return Err(ActorError::Settling);
        }
        match self.control {
            Control::Paused => Err(ActorError::Paused),
            Control::Running | Control::PauseRequested => Ok(()),
        }
    }

    pub(super) fn administer(
        &mut self,
        session: &SessionLease,
        command: AdminCommand,
    ) -> Result<Revision, ActorError> {
        self.authorize_admin(session)?;
        match command {
            AdminCommand::Resume if self.settlement.failed().is_some() => {
                return self.retry_settlement();
            }
            AdminCommand::Pause | AdminCommand::Resume => {}
        }
        self.check_close_intent()?;
        let next = match command {
            AdminCommand::Pause => {
                match self.control {
                    Control::Paused | Control::PauseRequested => return Ok(self.revision),
                    Control::Running => {}
                }
                if self.engine.pending_outcome().is_none() && self.between_hands() {
                    Control::Paused
                } else {
                    Control::PauseRequested
                }
            }
            AdminCommand::Resume => {
                if self.engine.pending_outcome().is_some() {
                    return Err(ActorError::Settling);
                }
                if !self.between_hands() {
                    return Err(crate::engine::errors::EngineError::IllegalAction.into());
                }
                match self.control {
                    Control::Running => return Ok(self.revision),
                    Control::Paused | Control::PauseRequested => Control::Running,
                }
            }
        };
        let revision = self
            .revision
            .checked_next()
            .map_err(|_| ActorError::Invariant)?;
        self.control = next;
        self.revision = revision;
        self.publish()?;
        self.publish_transport(ChangeKind::StateChanged);
        Ok(revision)
    }

    pub(super) const fn committed_control(&mut self) {
        match self.control {
            Control::PauseRequested => self.control = Control::Paused,
            Control::Running | Control::Paused => {}
        }
    }
}
