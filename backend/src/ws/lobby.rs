//! Read-only public projections. Registry lock is released before room locks;
//! every owner guard is released before awaiting a bounded actor reply.

use super::{
    admission::AdmissionError, handle::Room, ownership::RoomOwner, registry::RoomRegistry,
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
    pub reply: oneshot::Sender<Result<(usize, Phase), AdmissionError>>,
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
        let mut rooms: Vec<RoomSummary> = tokio::time::timeout(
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
        rooms.sort_by(|left, right| left.code.cmp(&right.code));
        Ok(LobbySnapshot {
            revision: revision.into(),
            rooms,
        })
    }
}

async fn summary(room: Arc<Room>, session: &SessionLease) -> Result<RoomSummary, AdmissionError> {
    let receiver = {
        let owner = room.owner.lock().map_err(|_| AdmissionError::Unavailable)?;
        match &*owner {
            RoomOwner::Lobby(members) => {
                return encode(&room, members.seats.len(), Phase::Waiting {});
            }
            RoomOwner::Stopped => return encode(&room, 0, Phase::Closed {}),
            RoomOwner::Running { port, .. } => {
                let (reply, receiver) = oneshot::channel();
                port.summary(SummaryRequest {
                    session: session.clone(),
                    reply,
                })?;
                receiver
            }
        }
    };
    let (occupied, phase) = receiver.await.map_err(|_| AdmissionError::Unavailable)??;
    encode(&room, occupied, phase)
}

fn encode(room: &Room, occupied: usize, phase: Phase) -> Result<RoomSummary, AdmissionError> {
    Ok(RoomSummary {
        room_id: room.identity.room_id.into(),
        incarnation_id: room.identity.incarnation_id.into(),
        code: room.code.clone(),
        name: room.settings.name().to_owned(),
        occupied_seats: OccupiedSeats::try_from(
            u32::try_from(occupied).map_err(|_| AdmissionError::Unavailable)?,
        )
        .map_err(|_| AdmissionError::Unavailable)?,
        settings: super::nlhe_transport::settings(&room.settings)
            .map_err(|_| AdmissionError::Unavailable)?,
        locked: room.password.is_some(),
        phase,
    })
}
