use super::{
    actor::RoomActor, commands::ActorError, delivery::Delivery, game::RoomGame,
    ownership::OwnerState,
};
use crate::{auth::SessionLease, engine::money::Revision};
use std::sync::Weak;

pub(super) struct CloseIntent {
    pub accepted: Revision,
    pub requester: Option<Weak<Delivery>>,
}

impl<Engine: RoomGame> RoomActor<Engine> {
    pub(super) const fn check_close_intent(&self) -> Result<(), ActorError> {
        if self.close_intent.is_some() {
            Err(ActorError::Closed)
        } else {
            Ok(())
        }
    }

    pub(super) fn request_close(
        &mut self,
        session: &SessionLease,
        requester: Option<Weak<Delivery>>,
    ) -> Result<Revision, ActorError> {
        self.authorize_admin(session)?;
        self.check_close_intent()?;
        let accepted = self
            .revision
            .checked_next()
            .map_err(|_| ActorError::Invariant)?;
        self.close_intent = Some(CloseIntent {
            accepted,
            requester,
        });
        self.revision = accepted;
        Ok(accepted)
    }

    pub(super) fn finalize_close(&mut self) -> Result<bool, ActorError> {
        if self.close_intent.is_some() {
            self.reject_wire_settings();
        }
        let Some(intent) = &self.close_intent else {
            return Ok(false);
        };
        if self.engine.pending_outcome().is_some()
            || self.turn.is_some()
            || self.engine.current_actor().is_some()
            || !self.between_hands()
        {
            return Ok(false);
        }
        if self.revision < intent.accepted {
            return Err(ActorError::Invariant);
        }
        let mut recipients = self.subscribers.clone();
        if let Some(requester) = &intent.requester
            && !recipients.iter().any(|sink| sink.ptr_eq(requester))
        {
            recipients.push(requester.clone());
        }
        self.drain_closed();
        for sink in recipients.iter().filter_map(Weak::upgrade) {
            sink.mark_closing(self.room.identity);
        }
        {
            let mut owner = self.room.owner.lock().map_err(|_| ActorError::Invariant)?;
            if !matches!(owner.state, OwnerState::Running { .. }) {
                return Err(ActorError::Invariant);
            }
            owner.state = OwnerState::IntentionalClosed {
                revision: self.revision,
            };
        }
        self.members.clear();
        for sink in recipients.iter().filter_map(Weak::upgrade) {
            sink.finish_close(self.room.identity, self.revision);
        }
        self.close_completed = true;
        self.room.notify_lobby();
        Ok(true)
    }
}
