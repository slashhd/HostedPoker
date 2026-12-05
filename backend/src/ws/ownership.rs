use super::{
    SeatView,
    admission::AdmissionError,
    handle::{Member, Members, Room},
    settings::RoomSettings,
};
use crate::{
    auth::{AuthError, SeatLease, SessionLease},
    engine::{
        ids::PlayerId,
        money::{ChipAmount, Revision},
    },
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
    pub access: super::access::AdmissionAccess,
    pub reply: oneshot::Sender<Result<bool, AdmissionError>>,
}

#[derive(Debug)]
pub(super) struct RoomOwner {
    pub settings: RoomSettings,
    pub access: super::access::AccessPolicy,
    pub state: OwnerState,
}

#[derive(Debug)]
pub(super) enum OwnerState {
    Lobby(Members),
    Running {
        port: Arc<dyn AdmissionPort>,
        transport: Option<Arc<dyn super::transport::TransportPort>>,
        seats: BTreeMap<PlayerId, SeatView>,
        ingress: BTreeMap<PlayerId, Arc<super::ingress::IngressGate>>,
        circulating: ChipAmount,
    },
    Stopped,
    IntentionalClosed {
        revision: Revision,
    },
}

impl RoomOwner {
    pub fn ingress(
        &self,
        player: PlayerId,
    ) -> Result<Arc<super::ingress::IngressGate>, super::commands::ActorError> {
        self.seat(player)
            .map_err(|_| super::commands::ActorError::Forbidden)?;
        match &self.state {
            OwnerState::Lobby(members) => members
                .seats
                .get(&player)
                .map(|member| Arc::clone(&member.ingress)),
            OwnerState::Running { ingress, .. } => ingress.get(&player).map(Arc::clone),
            OwnerState::Stopped | OwnerState::IntentionalClosed { .. } => None,
        }
        .ok_or(super::commands::ActorError::Forbidden)
    }

    pub fn seat(&self, player: PlayerId) -> Result<SeatView, AdmissionError> {
        match &self.state {
            OwnerState::Lobby(members) => {
                members.seats.get(&player).map(|member| member.seat.clone())
            }
            OwnerState::Running { seats, ingress, .. } => seats
                .get(&player)
                .filter(|_| ingress.contains_key(&player))
                .cloned(),
            OwnerState::Stopped | OwnerState::IntentionalClosed { .. } => None,
        }
        .ok_or(AdmissionError::Room)
    }

    pub fn occupancy(&self) -> Result<(usize, ChipAmount), AdmissionError> {
        match &self.state {
            OwnerState::Lobby(members) => Ok((members.seats.len(), members.circulating)),
            OwnerState::Running {
                seats, circulating, ..
            } => Ok((seats.len(), *circulating)),
            OwnerState::Stopped | OwnerState::IntentionalClosed { .. } => Err(AdmissionError::Room),
        }
    }
}

impl Room {
    pub(super) async fn admit(&self, request: AdmissionRequest) -> Result<bool, AdmissionError> {
        let receiver = {
            let mut owner = self.owner.lock().map_err(|_| AdmissionError::Unavailable)?;
            owner.access.check(&request.access)?;
            let RoomOwner {
                settings, state, ..
            } = &mut *owner;
            match state {
                OwnerState::Lobby(members) => {
                    let result = Self::admit_lobby(self.identity, (settings, members), request);
                    drop(owner);
                    if matches!(result, Ok(true)) {
                        self.notify_lobby();
                    }
                    return result;
                }
                OwnerState::Running { port, .. } => {
                    let (reply, receiver) = oneshot::channel();
                    port.submit(AdmissionRequest { reply, ..request })?;
                    receiver
                }
                OwnerState::Stopped | OwnerState::IntentionalClosed { .. } => {
                    return Err(AdmissionError::Room);
                }
            }
        };
        receiver.await.map_err(|_| AdmissionError::Unavailable)?
    }

    fn admit_lobby(
        identity: super::RoomIdentity,
        lobby: (&RoomSettings, &mut Members),
        request: AdmissionRequest,
    ) -> Result<bool, AdmissionError> {
        let (settings, members) = lobby;
        if !request.session.is_valid() {
            return Err(AuthError::Session.into());
        }
        let player = request.lease.principal().player_id();
        if members.seats.contains_key(&player) {
            return Ok(false);
        }
        let index = (0..settings.seats().value())
            .find(|index| {
                members
                    .seats
                    .values()
                    .all(|member| member.seat.index != *index)
            })
            .ok_or(AdmissionError::Full)?;
        let amount = request.amount.unwrap_or_else(|| settings.bounds().starting);
        settings
            .chips
            .validate_admission(amount, members.circulating)?;
        let inventory = if settings.visuals() {
            Some(settings.chips.admit(amount, members.circulating)?)
        } else {
            None
        };
        let circulating = members.circulating.checked_add(amount)?;
        let next_presence_order = members
            .next_presence_order
            .checked_add(1)
            .ok_or(AdmissionError::Unavailable)?;
        members.seats.insert(
            player,
            Member {
                ingress: super::ingress::IngressGate::new(
                    identity,
                    player,
                    members.next_presence_order,
                ),
                seat: SeatView {
                    index,
                    player_id: player,
                    stack: amount,
                    inventory,
                    admin: false,
                },
                lease: request.lease,
                presence_order: members.next_presence_order,
            },
        );
        members.circulating = circulating;
        members.next_presence_order = next_presence_order;
        Ok(true)
    }
}
