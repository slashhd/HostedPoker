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
        if let Some(delivery) = request.reply.delivery.upgrade()
            && !self.record_delivery(&delivery)
        {
            return;
        }
        let checked = self
            .check_wire_settings(&request.reply)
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
        if !request.reply.is_pending() {
            return Ok(());
        }
        if request.lease.startup.is_closed() {
            return Err(ActorError::Closed);
        }
        let result = self.check_wire_settings(&request.reply);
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
                            SettingsPreparationError::InvalidPassword => {
                                ProtocolError::InvalidPassword {}
                            }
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

    pub(super) fn reject_departing_settings(
        &mut self,
        identity: super::ingress::MembershipIdentity,
    ) {
        let Some(mut request) = self.wire_settings.take() else {
            return;
        };
        if request
            .reply
            .membership
            .as_ref()
            .is_some_and(|gate| gate.identity == identity)
        {
            let error = self
                .check_wire_settings(&request.reply)
                .err()
                .unwrap_or(ActorError::Closed);
            request.reply.resolve(self.revision, rejected(&error));
        }
        // Keep ownership of the one bounded worker receiver until it completes.
        // Its reply is disarmed, so completion and destruction cannot reach a new binding.
        self.wire_settings = WireSettingsPending::InFlight(request);
    }

    pub(super) fn reject_wire_registration(&self, request: BeginWireSettings<Engine>) {
        let error = self
            .check_wire_settings(&request.reply)
            .err()
            .unwrap_or(ActorError::Closed);
        request.reply.finish(self.revision, rejected(&error));
    }

    fn check_wire_settings(
        &self,
        reply: &super::wire_settings::SettingsReply,
    ) -> Result<(), ActorError> {
        let player = reply.session.principal().player_id();
        if !self.members.get(&player).is_some_and(|member| {
            reply
                .membership
                .as_ref()
                .is_some_and(|gate| gate.identity == member.ingress.identity)
        }) {
            return Err(ActorError::Forbidden);
        }
        self.check_settings(&reply.session)
    }
}

const fn rejected(error: &ActorError) -> CommandStatus {
    CommandStatus::Rejected {
        error: super::codec::actor_error(error),
    }
}
