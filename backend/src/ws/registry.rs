//! One bounded registry, with asynchronous preparation and atomic local admission.

use super::{
    Admission, RoomHandle, RoomIdentity,
    admission::{AdmissionContext, AdmissionError, JoinRoom, JoinTarget},
    handle::Room,
    limits::Limits,
    ownership::AdmissionRequest,
};
use crate::{
    auth::{AuthError, AuthService, PasswordHash, Passwords, SessionLease},
    db::Database,
    engine::ids::RoomId,
};
use rand::TryRngCore;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use tokio::sync::Semaphore;
use uuid::Uuid;

const ALPHABET: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

#[derive(Debug)]
pub(super) struct State {
    pub lobby_revision: crate::engine::money::Revision,
    pub rooms: HashMap<RoomId, Arc<Room>>,
    pub codes: HashMap<String, RoomId>,
    pub limits: Limits,
}

impl Default for State {
    fn default() -> Self {
        Self {
            lobby_revision: crate::engine::money::Revision::new(0),
            rooms: HashMap::new(),
            codes: HashMap::new(),
            limits: Limits::default(),
        }
    }
}

/// Startup-owned registry. Clone this handle, never construct one per room.
#[derive(Debug, Clone)]
pub struct RoomRegistry {
    pub(crate) database: Database,
    pub(crate) auth: AuthService,
    pub(super) state: Arc<Mutex<State>>,
    pub(super) jobs: Arc<Semaphore>,
    pub(super) lobby: Arc<super::lobby_live::Broker>,
}

impl RoomRegistry {
    pub(super) fn wire_member(
        &self,
        session: &SessionLease,
        identity: RoomIdentity,
    ) -> Result<super::ingress::MemberIngress, crate::protocol::errors::ProtocolError> {
        super::ingress::MemberIngress::new(self.member(session, identity)?)
            .map_err(|error| super::codec::actor_error(&error))
    }

    pub(super) fn member(
        &self,
        session: &SessionLease,
        identity: RoomIdentity,
    ) -> Result<RoomHandle, crate::protocol::errors::ProtocolError> {
        use crate::protocol::errors::ProtocolError;
        if !session.is_valid() {
            return Err(ProtocolError::Unauthorized {});
        }
        let room = self
            .resolve(&JoinTarget::Room(identity))
            .map_err(|_| ProtocolError::RoomUnavailable {})?;
        let handle = RoomHandle {
            room,
            session: session.clone(),
        };
        {
            let owner = handle
                .room
                .owner
                .lock()
                .map_err(|_| ProtocolError::Internal {})?;
            match &owner.state {
                super::ownership::OwnerState::Stopped
                | super::ownership::OwnerState::IntentionalClosed { .. } => {
                    return Err(ProtocolError::RoomUnavailable {});
                }
                super::ownership::OwnerState::Lobby(_)
                | super::ownership::OwnerState::Running { .. } => {
                    owner
                        .seat(session.principal().player_id())
                        .map_err(|_| ProtocolError::Forbidden {})?;
                }
            }
        }
        Ok(handle)
    }

    /// Uses the application's existing shared database and auth lifecycle owner.
    #[must_use]
    pub fn new(database: Database, auth: AuthService) -> Self {
        Self {
            database,
            auth,
            state: Arc::new(Mutex::new(State::default())),
            jobs: Arc::new(Semaphore::new(128)),
            lobby: Arc::new(super::lobby_live::Broker::default()),
        }
    }

    /// Authenticates ID/code admission identically and never repeats a same-room grant.
    /// # Errors
    /// Rejects stale selectors, wrong passwords, full rooms, invalid buy-ins and foreign seats.
    /// # Cancel Safety
    /// Preparation can be cancelled without granting a seat. Once submitted to a
    /// running actor, cancellation abandons only the reply; the actor retains an
    /// accepted grant and its auth lease. Rejoining returns that same grant.
    pub async fn join(
        &self,
        context: AdmissionContext,
        request: JoinRoom,
    ) -> Result<Admission, AdmissionError> {
        let _job = self
            .jobs
            .try_acquire()
            .map_err(|_| AdmissionError::Limited)?;
        let session = self.auth.authenticate(context.token.clone()).await?;
        let room = self.resolve(&request.target)?;
        let by_code = matches!(request.target, JoinTarget::Code(_));
        let password = {
            let owner = room.owner.lock().map_err(|_| AdmissionError::Unavailable)?;
            if owner.access.hidden && !by_code {
                return Err(AdmissionError::Room);
            }
            owner.access.password.clone()
        };
        if let Some(stored) = &password {
            let attempt = self
                .state
                .lock()
                .map_err(|_| AdmissionError::Unavailable)?
                .limits
                .password(session.principal().player_id(), context.address)?;
            let verified = match request.password {
                None => Err(AuthError::Credentials),
                Some(password) => {
                    Passwords::verify(password, PasswordHash::parse(stored.expose())?).await
                }
            };
            match verified {
                Ok(()) => drop(attempt),
                Err(AuthError::Credentials) => {
                    attempt.forget();
                    return Err(AdmissionError::Password);
                }
                Err(error) => {
                    drop(attempt);
                    return Err(error.into());
                }
            }
        }
        let seat_lease = self
            .auth
            .reserve_seat(context.token, room.identity.room_id)
            .await?;
        let (reply, _) = tokio::sync::oneshot::channel();
        let granted = room
            .admit(AdmissionRequest {
                session: session.clone(),
                lease: seat_lease,
                amount: request.buy_in,
                access: super::access::AdmissionAccess { by_code, password },
                reply,
            })
            .await?;
        Ok(Admission {
            handle: RoomHandle { room, session },
            granted,
        })
    }

    /// Registry size, available only to a live authenticated principal.
    /// # Errors
    /// Refuses invalid sessions and poisoned state.
    pub fn room_count(&self, session: &SessionLease) -> Result<usize, AdmissionError> {
        if !session.is_valid() {
            return Err(AuthError::Session.into());
        }
        Ok(self
            .state
            .lock()
            .map_err(|_| AdmissionError::Unavailable)?
            .rooms
            .len())
    }

    fn resolve(&self, target: &JoinTarget) -> Result<Arc<Room>, AdmissionError> {
        let state = self.state.lock().map_err(|_| AdmissionError::Unavailable)?;
        match target {
            JoinTarget::Id(id) => state
                .rooms
                .get(id)
                .map(Arc::clone)
                .ok_or(AdmissionError::Room),
            JoinTarget::Room(identity) => state
                .rooms
                .get(&identity.room_id)
                .filter(|room| room.identity == *identity)
                .map(Arc::clone)
                .ok_or(AdmissionError::Room),
            JoinTarget::Code(code) => {
                if code.len() != 8 || !code.bytes().all(|byte| ALPHABET.contains(&byte)) {
                    return Err(AdmissionError::Room);
                }
                state
                    .codes
                    .get(code)
                    .and_then(|id| state.rooms.get(id))
                    .map(Arc::clone)
                    .ok_or(AdmissionError::Room)
            }
        }
    }

    pub(super) fn fresh_identity(&self) -> Result<(RoomIdentity, String), AdmissionError> {
        for _ in 0..16 {
            let mut bytes = [0; 40];
            rand::rngs::OsRng
                .try_fill_bytes(&mut bytes)
                .map_err(|_| AdmissionError::Unavailable)?;
            let (room, rest) = bytes.split_at(16);
            let (incarnation, code) = rest.split_at(16);
            let identity = RoomIdentity {
                room_id: RoomId::from_uuid(
                    Uuid::from_slice(room).map_err(|_| AdmissionError::Unavailable)?,
                ),
                incarnation_id: Uuid::from_slice(incarnation)
                    .map_err(|_| AdmissionError::Unavailable)?,
            };
            let code: String = code
                .iter()
                .map(|byte| {
                    ALPHABET
                        .get(usize::from(byte & 31))
                        .copied()
                        .map(char::from)
                        .ok_or(AdmissionError::Unavailable)
                })
                .collect::<Result<_, _>>()?;
            let state = self.state.lock().map_err(|_| AdmissionError::Unavailable)?;
            if !state.codes.contains_key(&code)
                && !state.rooms.contains_key(&identity.room_id)
                && state
                    .rooms
                    .values()
                    .all(|room| room.identity.incarnation_id != identity.incarnation_id)
            {
                return Ok((identity, code));
            }
        }
        Err(AdmissionError::Unavailable)
    }
}
