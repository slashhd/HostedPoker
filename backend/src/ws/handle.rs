use super::{admission::AdmissionError, ownership::RoomOwner, settings::RoomSettings};
use crate::{
    auth::{SeatLease, SessionLease},
    db::Database,
    engine::{
        chips::Inventory,
        ids::{PlayerId, RoomId},
        money::ChipAmount,
    },
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};
use uuid::Uuid;

/// A room lifetime; neither component is an authentication credential.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoomIdentity {
    /// Public room identifier.
    pub room_id: RoomId,
    /// Fresh OS-entropy incarnation for stale-state guards.
    pub incarnation_id: Uuid,
}

/// Immutable public accounting copy, never mutable membership authority.
#[derive(Debug, Clone)]
pub struct SeatView {
    /// Stable index allocated once at admission.
    pub index: u32,
    /// Session-authenticated identity.
    pub player_id: PlayerId,
    /// Exact granted balance.
    pub stack: ChipAmount,
    /// Exact physical inventory; absent in numeric-only mode.
    pub inventory: Option<Inventory>,
    /// Creator's administration role.
    pub admin: bool,
}

#[derive(Debug)]
pub(super) struct Member {
    pub seat: SeatView,
    pub lease: SeatLease,
    pub presence_order: u64,
}

#[derive(Debug)]
pub(super) struct Members {
    pub seats: BTreeMap<PlayerId, Member>,
    pub circulating: ChipAmount,
    pub next_presence_order: u64,
}

#[derive(Debug)]
pub(super) struct Room {
    pub identity: RoomIdentity,
    pub code: String,
    pub password: Option<Arc<crate::auth::PasswordHash>>,
    pub database: Database,
    pub owner: Mutex<RoomOwner>,
    pub lobby: std::sync::Weak<super::lobby_live::Broker>,
}

impl Room {
    pub(super) fn notify_lobby(&self) {
        if let Some(lobby) = self.lobby.upgrade() {
            lobby.notify();
        }
    }
}

/// Session-bound read handle; membership and its lease stay with the room owner.
#[derive(Debug, Clone)]
pub struct RoomHandle {
    pub(super) room: Arc<Room>,
    pub(super) session: SessionLease,
}

/// Admission response. Dropping it never releases an occupied room seat.
#[derive(Debug)]
pub struct Admission {
    /// Authenticated handle to this exact room lifetime.
    pub handle: RoomHandle,
    /// True only when an inventory was first granted, false on an idempotent rejoin.
    pub granted: bool,
}

impl RoomHandle {
    /// Public room lifetime.
    #[must_use]
    pub fn identity(&self) -> RoomIdentity {
        self.room.identity
    }

    /// Reads code only while this handle's session remains authorized.
    /// # Errors
    /// Refuses expired or revoked sessions.
    pub fn code(&self) -> Result<&str, AdmissionError> {
        self.authorize()?;
        Ok(&self.room.code)
    }

    /// Reads an owned configuration snapshot under live session authority.
    /// # Errors
    /// Refuses expired or revoked sessions and poisoned state.
    pub fn settings(&self) -> Result<RoomSettings, AdmissionError> {
        self.authorize()?;
        Ok(self
            .room
            .owner
            .lock()
            .map_err(|_| AdmissionError::Unavailable)?
            .settings
            .clone())
    }

    /// The same startup database service is retained by every room.
    /// # Errors
    /// Refuses expired or revoked sessions.
    pub fn database(&self) -> Result<&Database, AdmissionError> {
        self.authorize()?;
        Ok(&self.room.database)
    }

    /// Fresh own-seat accounting, not a copied grant usable for mutation.
    /// # Errors
    /// Refuses invalid authority, missing membership or poisoned state.
    pub fn seat(&self) -> Result<SeatView, AdmissionError> {
        self.authorize()?;
        self.room
            .owner
            .lock()
            .map_err(|_| AdmissionError::Unavailable)?
            .seat(self.session.principal().player_id())
    }

    /// Current public occupied-seat count and exact circulating total.
    /// # Errors
    /// Refuses invalid authority or poisoned state.
    pub fn occupancy(&self) -> Result<(usize, ChipAmount), AdmissionError> {
        self.authorize()?;
        let owner = self
            .room
            .owner
            .lock()
            .map_err(|_| AdmissionError::Unavailable)?;
        owner.occupancy()
    }

    fn authorize(&self) -> Result<(), AdmissionError> {
        if !self.session.is_valid() {
            return Err(crate::auth::AuthError::Session.into());
        }
        Ok(())
    }
}
