use super::{
    SeatView,
    admission::AdmissionError,
    handle::{Member, Members, Room},
};
use crate::{
    auth::{AuthError, SeatLease, SessionLease},
    engine::{ids::PlayerId, money::ChipAmount},
};
use std::{collections::BTreeMap, fmt::Debug, sync::Arc};
use tokio::sync::oneshot;

pub(super) trait AdmissionPort: Debug + Send + Sync {
    fn submit(&self, request: AdmissionRequest) -> Result<(), AdmissionError>;
    fn summary(&self, request: super::lobby::SummaryRequest) -> Result<(), AdmissionError>;
}

pub(super) struct AdmissionRequest {
    pub session: SessionLease,
    pub lease: SeatLease,
    pub amount: Option<ChipAmount>,
    pub reply: oneshot::Sender<Result<bool, AdmissionError>>,
}

#[derive(Debug)]
pub(super) enum RoomOwner {
    Lobby(Members),
    Running {
        port: Arc<dyn AdmissionPort>,
        transport: Option<Arc<dyn super::transport::TransportPort>>,
        seats: BTreeMap<PlayerId, SeatView>,
        circulating: ChipAmount,
    },
    Stopped,
}

impl RoomOwner {
    pub fn seat(&self, player: PlayerId) -> Result<SeatView, AdmissionError> {
        match self {
            Self::Lobby(members) => members.seats.get(&player).map(|member| member.seat.clone()),
            Self::Running { seats, .. } => seats.get(&player).cloned(),
            Self::Stopped => None,
        }
        .ok_or(AdmissionError::Room)
    }

    pub fn occupancy(&self) -> Result<(usize, ChipAmount), AdmissionError> {
        match self {
            Self::Lobby(members) => Ok((members.seats.len(), members.circulating)),
            Self::Running {
                seats, circulating, ..
            } => Ok((seats.len(), *circulating)),
            Self::Stopped => Err(AdmissionError::Room),
        }
    }
}

impl Room {
    pub(super) async fn admit(&self, request: AdmissionRequest) -> Result<bool, AdmissionError> {
        let receiver = {
            let mut owner = self.owner.lock().map_err(|_| AdmissionError::Unavailable)?;
            match &mut *owner {
                RoomOwner::Lobby(members) => {
                    let result = self.admit_lobby(members, request);
                    drop(owner);
                    if matches!(result, Ok(true)) {
                        self.notify_lobby();
                    }
                    return result;
                }
                RoomOwner::Running { port, .. } => {
                    let (reply, receiver) = oneshot::channel();
                    port.submit(AdmissionRequest { reply, ..request })?;
                    receiver
                }
                RoomOwner::Stopped => return Err(AdmissionError::Room),
            }
        };
        receiver.await.map_err(|_| AdmissionError::Unavailable)?
    }

    fn admit_lobby(
        &self,
        members: &mut Members,
        request: AdmissionRequest,
    ) -> Result<bool, AdmissionError> {
        if !request.session.is_valid() {
            return Err(AuthError::Session.into());
        }
        let player = request.lease.principal().player_id();
        if members.seats.contains_key(&player) {
            return Ok(false);
        }
        let index = (0..self.settings.seats().value())
            .find(|index| {
                members
                    .seats
                    .values()
                    .all(|member| member.seat.index != *index)
            })
            .ok_or(AdmissionError::Full)?;
        let amount = request
            .amount
            .unwrap_or_else(|| self.settings.bounds().starting);
        self.settings
            .chips
            .validate_admission(amount, members.circulating)?;
        let inventory = if self.settings.visuals() {
            Some(self.settings.chips.admit(amount, members.circulating)?)
        } else {
            None
        };
        let circulating = members.circulating.checked_add(amount)?;
        members.seats.insert(
            player,
            Member {
                seat: SeatView {
                    index,
                    player_id: player,
                    stack: amount,
                    inventory,
                    admin: false,
                },
                lease: request.lease,
            },
        );
        members.circulating = circulating;
        Ok(true)
    }
}
