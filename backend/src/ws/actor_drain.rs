use super::{
    actor::RoomActor,
    admission::AdmissionError,
    commands::{ActorError, Message},
    game::RoomGame,
};
use crate::protocol::{
    dto::counts::V1,
    errors::ProtocolError,
    events::{CommandStatus, ServerMessage},
};

impl<Engine: RoomGame> RoomActor<Engine> {
    pub(super) fn drain_closed(&mut self) {
        self.inbox.close();
        while let Ok(message) = self.inbox.try_recv() {
            match message {
                Message::BeginWireSettings(request) => self.reject_wire_registration(request),
                Message::Close(_, reply)
                | Message::Start(_, reply)
                | Message::Admin { reply, .. }
                | Message::Action { reply, .. }
                | Message::ReplaceSettings { reply, .. } => {
                    drop(reply.send(Err(ActorError::Closed)));
                }
                Message::Depart(request) => {
                    drop(request.reply.send(Err(ActorError::Closed)));
                }
                Message::CheckSettings(_, reply) => {
                    drop(reply.send(Err(ActorError::Closed)));
                }
                Message::Snapshot(_, reply) => {
                    drop(reply.send(Err(ActorError::Closed)));
                }
                Message::Admit(request) => {
                    drop(request.lease);
                    drop(request.reply.send(Err(AdmissionError::Room)));
                }
                Message::PublicSummary(request) => {
                    drop(request.reply.send(Err(AdmissionError::Room)));
                }
                Message::Wire(request) => request.delivery.push(&ServerMessage::CommandResult {
                    protocol_version: V1,
                    command_id: request.command,
                    revision: self.revision.into(),
                    status: CommandStatus::Rejected {
                        error: ProtocolError::RoomUnavailable {},
                    },
                }),
                Message::System(_) => {}
            }
        }
    }
}
