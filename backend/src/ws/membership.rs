use super::{actor::RoomActor, commands::ActorError, game::RoomGame};
use crate::{auth::SessionLease, engine::money::Revision, protocol::events::ChangeKind};

impl<Engine: RoomGame> RoomActor<Engine> {
    pub(super) fn set_sit_out(
        &mut self,
        session: &SessionLease,
        sit_out: bool,
    ) -> Result<Revision, ActorError> {
        let player = self.authorize(session)?;
        self.check_close_intent()?;
        if self.engine.is_sitting_out(player)? == sit_out {
            return Ok(self.revision);
        }
        let revision = self
            .revision
            .checked_next()
            .map_err(|_| ActorError::Invariant)?;
        if self.engine.set_sit_out(player, sit_out)? {
            self.revision = revision;
            self.publish()?;
            self.publish_transport(ChangeKind::StateChanged);
        }
        Ok(self.revision)
    }
}
