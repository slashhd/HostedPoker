use super::{RoomService, RuntimeError};
use crate::{
    chip_service::prepare_custom_solver,
    engine::money::Revision,
    ws::{
        PreparedSettings, RoomHandle, admission::AdmissionError, mailbox::ActorHandle,
        nlhe::NlheGame, settings::RoomSettings,
    },
};
use std::sync::Arc;

impl RoomService {
    /// Prepares a complete pre-first-hand replacement for the authenticated sole admin.
    /// # Errors
    /// Rejects stopped startup ownership, foreign registry/room capabilities, exhausted
    /// admission jobs, actor eligibility/inbox failures and custom solver failures.
    /// Eligibility is advisory before preparation and rechecked atomically by the actor.
    /// # Cancel Safety
    /// Before enqueue, cancellation does not mutate the room. A started blocking worker
    /// retains its own permit until completion. After accepted enqueue, losing the reply
    /// cannot undo the edit. The admission job permit is held through submission/reply.
    #[expect(
        clippy::too_many_arguments,
        reason = "public contract takes the typed actor, authenticated member and checked replacement"
    )]
    pub async fn update_settings(
        &self,
        actor: &ActorHandle<NlheGame>,
        member: &RoomHandle,
        settings: RoomSettings,
    ) -> Result<Revision, RuntimeError> {
        self.check_settings_runtime()?;
        actor.check_room(member)?;
        {
            let state = self
                .registry
                .state
                .lock()
                .map_err(|_| AdmissionError::Unavailable)?;
            if !state
                .rooms
                .get(&member.identity().room_id)
                .is_some_and(|room| Arc::ptr_eq(room, &member.room))
            {
                return Err(AdmissionError::Room.into());
            }
        }
        let _job = self
            .registry
            .jobs
            .try_acquire()
            .map_err(|_| AdmissionError::Limited)?;
        actor.check_settings(member).await?;
        let solver = match &settings.custom {
            Some(denominations) => Some(
                prepare_custom_solver(denominations.clone())
                    .await
                    .map_err(AdmissionError::from)?,
            ),
            None => None,
        };
        self.check_settings_runtime()?;
        let prepared = PreparedSettings::new(settings, move |settings, grants| {
            NlheGame::new(settings, grants, solver)
        });
        Ok(actor.replace_settings(member, prepared).await?)
    }

    fn check_settings_runtime(&self) -> Result<(), RuntimeError> {
        if self.slots.is_closed() || self.state.upgrade().is_none() {
            return Err(RuntimeError::Stopped);
        }
        Ok(())
    }
}
