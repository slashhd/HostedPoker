use super::{
    PreparedSettings, RoomHandle,
    commands::{ActorError, Message},
    game::RoomGame,
    mailbox::ActorHandle,
};
use crate::engine::money::Revision;
use tokio::sync::oneshot;

impl<Engine: RoomGame> ActorHandle<Engine> {
    /// Checks current settings-edit eligibility without reserving later acceptance.
    /// # Errors
    /// Rejects foreign rooms, invalid/non-admin authority, frozen settings or inbox failure.
    pub async fn check_settings(&self, member: &RoomHandle) -> Result<(), ActorError> {
        self.check_room(member)?;
        let (reply, receiver) = oneshot::channel();
        self.send(Message::CheckSettings(member.session.clone(), reply))?;
        receiver.await.map_err(|_| ActorError::Closed)?
    }

    /// Replaces complete settings and the sole admin's initial grant before the first hand.
    /// # Errors
    /// Rechecks eligibility and rejects invalid candidates or unavailable publication/inbox.
    /// # Cancel Safety
    /// Once enqueued, abandoning the reply does not undo the replacement.
    pub async fn replace_settings(
        &self,
        member: &RoomHandle,
        prepared: PreparedSettings<Engine>,
    ) -> Result<Revision, ActorError> {
        self.check_room(member)?;
        let (reply, receiver) = oneshot::channel();
        self.send(Message::ReplaceSettings {
            session: member.session.clone(),
            prepared,
            reply,
        })?;
        receiver.await.map_err(|_| ActorError::Closed)?
    }
}
