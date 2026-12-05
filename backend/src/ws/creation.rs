use super::{
    Admission, RoomHandle, SeatView,
    admission::{AdmissionContext, AdmissionError, CreateRoom},
    handle::{Member, Members, Room},
    ownership::{OwnerState, RoomOwner},
    registry::RoomRegistry,
};
use crate::{
    auth::{AuthError, Passwords},
    chip_service::prepare_custom_solver,
    engine::{chips::CustomSolverLease, money::ChipAmount},
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

impl RoomRegistry {
    /// Creates a room and exactly one creator/admin grant.
    /// # Errors
    /// Refuses authentication, rate/resource limits, entropy and invalid worker results.
    /// # Cancel Safety
    /// All awaits precede publication. Temporary seat leases drop on cancellation;
    /// started password/solver workers retain their own bounded permits.
    pub async fn create(
        &self,
        context: AdmissionContext,
        request: CreateRoom,
    ) -> Result<Admission, AdmissionError> {
        self.create_prepared(context, request)
            .await
            .map(|(admission, _solver)| admission)
    }

    pub(super) async fn create_prepared(
        &self,
        context: AdmissionContext,
        request: CreateRoom,
    ) -> Result<(Admission, Option<CustomSolverLease>), AdmissionError> {
        let _job = self
            .jobs
            .try_acquire()
            .map_err(|_| AdmissionError::Limited)?;
        let session = self.auth.authenticate(context.token.clone()).await?;
        {
            let mut state = self.state.lock().map_err(|_| AdmissionError::Unavailable)?;
            if state.rooms.len() >= 128 {
                return Err(AdmissionError::RoomLimit);
            }
            state
                .limits
                .creation(session.principal().player_id(), context.address)?;
        }
        let password = match request.password {
            None => None,
            Some(password) => Some(Arc::new(Passwords::hash(password).await?)),
        };
        let solver = match &request.settings.custom {
            Some(denominations) => Some(prepare_custom_solver(denominations.clone()).await?),
            None => None,
        };
        let (identity, code) = self.fresh_identity()?;
        let seat_lease = self
            .auth
            .reserve_seat(context.token, identity.room_id)
            .await?;
        if !session.is_valid() {
            return Err(AuthError::Session.into());
        }
        let members = creator_members(identity, &request.settings, seat_lease)?;
        let room = Arc::new(Room {
            identity,
            code: code.clone(),
            database: self.database.clone(),
            owner: Mutex::new(RoomOwner {
                access: super::access::AccessPolicy {
                    hidden: request.hidden,
                    password,
                },
                settings: request.settings,
                state: OwnerState::Lobby(members),
            }),
            lobby: Arc::downgrade(&self.lobby),
        });
        let mut state = self.state.lock().map_err(|_| AdmissionError::Unavailable)?;
        if state.rooms.len() >= 128 {
            return Err(AdmissionError::RoomLimit);
        }
        if state.codes.contains_key(&code)
            || state.rooms.contains_key(&identity.room_id)
            || state
                .rooms
                .values()
                .any(|room| room.identity.incarnation_id == identity.incarnation_id)
        {
            return Err(AdmissionError::Unavailable);
        }
        if !session.is_valid() {
            return Err(AuthError::Session.into());
        }
        state.codes.insert(code, identity.room_id);
        state.rooms.insert(identity.room_id, Arc::clone(&room));
        drop(state);
        self.lobby.notify();
        Ok((
            Admission {
                handle: RoomHandle { room, session },
                granted: true,
            },
            solver,
        ))
    }
}

fn creator_members(
    identity: super::RoomIdentity,
    settings: &super::settings::RoomSettings,
    lease: crate::auth::SeatLease,
) -> Result<Members, AdmissionError> {
    let amount = settings.bounds().starting;
    let inventory = if settings.visuals() {
        Some(settings.chips.admit(amount, ChipAmount::ZERO)?)
    } else {
        settings
            .chips
            .validate_admission(amount, ChipAmount::ZERO)?;
        None
    };
    let player = lease.principal().player_id();
    Ok(Members {
        seats: BTreeMap::from([(
            player,
            Member {
                ingress: super::ingress::IngressGate::new(identity, player, 0),
                seat: SeatView {
                    index: 0,
                    player_id: player,
                    stack: amount,
                    inventory,
                    admin: true,
                },
                lease,
                presence_order: 0,
            },
        )]),
        circulating: amount,
        next_presence_order: 1,
    })
}
