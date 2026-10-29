use super::{
    commands::{ActorError, Message},
    game::RoomGame,
    mailbox::ActorHandle,
    wire_settings::BeginWireSettings,
};
use tokio::sync::mpsc::error::TrySendError;

impl<Engine: RoomGame> ActorHandle<Engine> {
    pub(super) fn begin_wire_settings(
        &self,
        request: BeginWireSettings<Engine>,
    ) -> Result<(), ActorError> {
        match self.sender.try_send(Message::BeginWireSettings(request)) {
            Ok(()) => Ok(()),
            Err(error) => {
                let (error, message) = match error {
                    TrySendError::Full(message) => (ActorError::Busy, message),
                    TrySendError::Closed(message) => (ActorError::Closed, message),
                };
                if let Message::BeginWireSettings(mut request) = message {
                    request.reply.disarm();
                }
                Err(error)
            }
        }
    }
}
