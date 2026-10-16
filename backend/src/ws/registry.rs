//! One bounded registry, with asynchronous preparation and atomic local admission.

use super::{
    Admission, RoomHandle, RoomIdentity, SeatView,
    admission::{AdmissionContext, AdmissionError, JoinRoom, JoinTarget},
    handle::{Member, Room},
    limits::Limits,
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

#[derive(Debug, Default)]
pub(super) struct State {
    pub rooms: HashMap<RoomId, Arc<Room>>,
    pub codes: HashMap<String, RoomId>,
    pub limits: Limits,
}

/// Startup-owned registry. Clone this handle, never construct one per room.
#[derive(Debug, Clone)]
pub struct RoomRegistry {
    pub(super) database: Database,
    pub(super) auth: AuthService,
    pub(super) state: Arc<Mutex<State>>,
    pub(super) jobs: Arc<Semaphore>,
}

impl RoomRegistry {
    /// Uses the application's existing shared database and auth lifecycle owner.
    #[must_use]
    pub fn new(database: Database, auth: AuthService) -> Self {
        Self {
            database,
            auth,
            state: Arc::new(Mutex::new(State::default())),
            jobs: Arc::new(Semaphore::new(128)),
        }
    }

    /// Authenticates ID/code admission identically and never repeats a same-room grant.
    /// # Errors
    /// Rejects stale selectors, wrong passwords, full rooms, invalid buy-ins and foreign seats.
    /// # Cancel Safety
    /// Membership changes only in the final synchronous critical section. No await
    /// separates inventory/circulation checks from retaining the auth-issued seat lease.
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
        if let Some(stored) = &room.password {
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
        let mut members = room
            .members
            .lock()
            .map_err(|_| AdmissionError::Unavailable)?;
        if !session.is_valid() {
            return Err(AuthError::Session.into());
        }
        let player = seat_lease.principal().player_id();
        if members.seats.contains_key(&player) {
            drop(members);
            return Ok(Admission {
                handle: RoomHandle { room, session },
                granted: false,
            });
        }
        if members.seats.len()
            >= usize::try_from(room.settings.seats().value())
                .map_err(|_| AdmissionError::Unavailable)?
        {
            return Err(AdmissionError::Full);
        }
        let amount = request
            .buy_in
            .unwrap_or_else(|| room.settings.bounds().starting);
        room.settings
            .chips
            .validate_admission(amount, members.circulating)?;
        let inventory = if room.settings.visuals() {
            Some(room.settings.chips.admit(amount, members.circulating)?)
        } else {
            None
        };
        let index = (0..room.settings.seats().value())
            .find(|index| {
                members
                    .seats
                    .values()
                    .all(|member| member.seat.index != *index)
            })
            .ok_or(AdmissionError::Full)?;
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
                _lease: seat_lease,
            },
        );
        members.circulating = circulating;
        drop(members);
        Ok(Admission {
            handle: RoomHandle { room, session },
            granted: true,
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
