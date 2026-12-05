//! Read-only public projections. Registry lock is released before room locks;
//! every owner guard is released before awaiting a bounded actor reply.

#[cfg(test)]
mod tests;

use super::{
    admission::AdmissionError, handle::Room, ownership::OwnerState, registry::RoomRegistry,
    settings::RoomSettings,
};
use crate::{
    auth::{AuthError, SessionLease},
    protocol::dto::{
        counts::OccupiedSeats,
        views::{LobbySnapshot, Phase, RoomSummary},
    },
};
use futures_util::{StreamExt, TryStreamExt, stream};
use std::{sync::Arc, time::Duration};
use tokio::sync::oneshot;

pub(super) struct SummaryRequest {
    pub session: SessionLease,
    pub reply: oneshot::Sender<Result<PublicRoomObservation, AdmissionError>>,
}

pub(super) struct PublicRoomObservation {
    pub occupied: usize,
    pub phase: Phase,
    pub settings: RoomSettings,
    pub access: crate::protocol::dto::access::RoomAccess,
}

impl RoomRegistry {
    /// Captures bounded public summaries without requiring a seat.
    /// Revision identifies the capture, not a retained lobby history or room revision.
    /// # Errors
    /// Rejects invalid sessions, exhausted budgets, failed actors and poisoned state.
    pub async fn lobby_snapshot(
        &self,
        session: &SessionLease,
    ) -> Result<LobbySnapshot, AdmissionError> {
        if !session.is_valid() {
            return Err(AuthError::Session.into());
        }
        let _job = self
            .jobs
            .try_acquire()
            .map_err(|_| AdmissionError::Limited)?;
        let (revision, rooms) = {
            let mut state = self.state.lock().map_err(|_| AdmissionError::Unavailable)?;
            let revision = state.lobby_revision;
            state.lobby_revision = revision.checked_next()?;
            (
                revision,
                state.rooms.values().map(Arc::clone).collect::<Vec<_>>(),
            )
        };
        let observations: Vec<Option<RoomSummary>> = tokio::time::timeout(
            Duration::from_secs(5),
            stream::iter(rooms)
                .map(|room| summary(room, session))
                .buffer_unordered(128)
                .try_collect(),
        )
        .await
        .map_err(|_| AdmissionError::Unavailable)??;
        if !session.is_valid() {
            return Err(AuthError::Session.into());
        }
        let mut rooms: Vec<_> = observations.into_iter().flatten().collect();
        rooms.sort_by(|left, right| left.code.cmp(&right.code));
        Ok(LobbySnapshot {
            revision: revision.into(),
            rooms,
        })
    }
}

async fn summary(
    room: Arc<Room>,
    session: &SessionLease,
) -> Result<Option<RoomSummary>, AdmissionError> {
    let receiver = {
        let owner = room.owner.lock().map_err(|_| AdmissionError::Unavailable)?;
        if owner.access.hidden {
            return Ok(None);
        }
        match &owner.state {
            OwnerState::Lobby(members) => {
                let observation = PublicRoomObservation {
                    occupied: members.seats.len(),
                    phase: Phase::Waiting {},
                    settings: owner.settings.clone(),
                    access: owner.access.view(&room.code),
                };
                drop(owner);
                return encode(&room, observation);
            }
            OwnerState::Stopped | OwnerState::IntentionalClosed { .. } => {
                let observation = PublicRoomObservation {
                    occupied: 0,
                    phase: Phase::Closed {},
                    settings: owner.settings.clone(),
                    access: owner.access.view(&room.code),
                };
                drop(owner);
                return encode(&room, observation);
            }
            OwnerState::Running { port, .. } => {
                let (reply, receiver) = oneshot::channel();
                port.summary(SummaryRequest {
                    session: session.clone(),
                    reply,
                })?;
                receiver
            }
        }
    };
    let observation = receiver.await.map_err(|_| AdmissionError::Unavailable)??;
    encode(&room, observation)
}

fn encode(
    room: &Room,
    observation: PublicRoomObservation,
) -> Result<Option<RoomSummary>, AdmissionError> {
    if observation.access.hidden {
        return Ok(None);
    }
    Ok(Some(RoomSummary {
        room_id: room.identity.room_id.into(),
        incarnation_id: room.identity.incarnation_id.into(),
        code: room.code.clone(),
        name: observation.settings.name().to_owned(),
        occupied_seats: OccupiedSeats::try_from(
            u32::try_from(observation.occupied).map_err(|_| AdmissionError::Unavailable)?,
        )
        .map_err(|_| AdmissionError::Unavailable)?,
        settings: super::nlhe_transport::settings(&observation.settings)
            .map_err(|_| AdmissionError::Unavailable)?,
        locked: observation.access.locked,
        phase: observation.phase,
    }))
}
