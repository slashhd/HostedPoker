use super::{
    actor::RoomActor,
    commands::ActorError,
    game::RoomGame,
    wire_settings::{
        BeginWireSettings, SettingsPreparationError, WireSettingsCompletion, WireSettingsPending,
    },
};
use crate::protocol::{errors::ProtocolError, events::CommandStatus};

impl<Engine: RoomGame> RoomActor<Engine> {
    pub(super) fn begin_wire_settings(&mut self, request: BeginWireSettings<Engine>) {
        let checked = self
            .check_settings(&request.reply.session)
            .and(match &self.wire_settings {
                WireSettingsPending::Idle => Ok(()),
                WireSettingsPending::InFlight(_) => Err(ActorError::Busy),
            });
        match checked {
            Ok(()) => {
                self.wire_settings = WireSettingsPending::InFlight(request);
                if let WireSettingsPending::InFlight(request) = &self.wire_settings {
                    request.control.proceed();
                }
            }
            Err(error) => request.reply.finish(self.revision, rejected(&error)),
        }
    }

    pub(super) fn complete_wire_settings(
        &mut self,
        completion: WireSettingsCompletion<Engine>,
    ) -> Result<(), ActorError> {
        let request = self.wire_settings.take().ok_or(ActorError::Invariant)?;
        if request.lease.startup.is_closed() {
            return Err(ActorError::Closed);
        }
        let result = self.check_settings(&request.reply.session);
        let (revision, status) = match result {
            Err(error) => (self.revision, rejected(&error)),
            Ok(()) => match completion.into_result() {
                Ok(prepared) => match self.replace_settings(&request.reply.session, prepared) {
                    Ok(revision) => (revision, CommandStatus::Accepted {}),
                    Err(error) => (self.revision, rejected(&error)),
                },
                Err(error) => (
                    self.revision,
                    CommandStatus::Rejected {
                        error: match error {
                            SettingsPreparationError::InvalidSettings => {
                                ProtocolError::InvalidSettings {}
                            }
                            SettingsPreparationError::Busy => ProtocolError::RateLimited {},
                            SettingsPreparationError::Internal => ProtocolError::Internal {},
                        },
                    },
                ),
            },
        };
        request.reply.finish(revision, status);
        Ok(())
    }

    pub(super) fn reject_wire_settings(&mut self) {
        if let Some(request) = self.wire_settings.take() {
            self.reject_wire_registration(request);
        }
    }

    pub(super) fn reject_wire_registration(&self, request: BeginWireSettings<Engine>) {
        let error = self
            .check_settings(&request.reply.session)
            .err()
            .unwrap_or(ActorError::Closed);
        request.reply.finish(self.revision, rejected(&error));
    }
}

const fn rejected(error: &ActorError) -> CommandStatus {
    CommandStatus::Rejected {
        error: super::codec::actor_error(error),
    }
}
