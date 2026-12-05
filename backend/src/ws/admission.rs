//! Typed admission requests and failures; credentials never become public IDs.

use super::{
    RoomIdentity,
    settings::{RoomSettings, SettingsError},
};
use crate::{
    auth::{AuthError, Password, SessionToken},
    chip_service::ChipServiceError,
    engine::{
        chips::ChipError,
        money::{ChipAmount, MoneyError},
    },
};
use std::net::IpAddr;

/// Authenticated request context supplied by the trusted transport adapter.
#[derive(Debug)]
pub struct AdmissionContext {
    /// Secret session cookie, never a player identifier.
    pub token: SessionToken,
    /// Transport peer, never an unchecked forwarding header.
    pub address: IpAddr,
}

/// New-room configuration; creator is automatically seated as administrator.
#[derive(Debug)]
pub struct CreateRoom {
    /// Fully checked room settings.
    pub settings: RoomSettings,
    /// Optional already parsed configuration password.
    pub password: Option<Password>,
    /// Hidden rooms require a code and never appear in discovery.
    pub hidden: bool,
}

/// All selectors follow the identical password and membership path.
#[derive(Debug, Clone)]
pub enum JoinTarget {
    /// Exact room lifetime, rejecting stale incarnations.
    Room(RoomIdentity),
    /// Current lifetime selected by a REST room identifier.
    Id(crate::engine::ids::RoomId),
    /// Eight-character unambiguous code.
    Code(String),
}

/// No requested identity or balance is accepted as authority.
#[derive(Debug)]
pub struct JoinRoom {
    /// Public selector, not admission authority.
    pub target: JoinTarget,
    /// Required for protected rooms, including rejoin.
    pub password: Option<Password>,
    /// None selects the configured starting stack; rejoin never grants again.
    pub buy_in: Option<ChipAmount>,
}

/// Stable service-layer failures, without secrets or database details.
#[derive(Debug, thiserror::Error)]
pub enum AdmissionError {
    /// Authentication, session expiry or global membership fence refused access.
    #[error(transparent)]
    Auth(#[from] AuthError),
    /// Invalid creation settings.
    #[error(transparent)]
    Settings(#[from] SettingsError),
    /// Invalid buy-in, inventory or circulating total.
    #[error(transparent)]
    Chips(#[from] ChipError),
    /// Checked balance arithmetic failed.
    #[error(transparent)]
    Money(#[from] MoneyError),
    /// Bounded custom solver refused or failed work.
    #[error(transparent)]
    Solver(#[from] ChipServiceError),
    /// Password is absent or incorrect.
    #[error("room password required or incorrect")]
    Password,
    /// Malformed, unknown or stale room selector.
    #[error("room unavailable")]
    Room,
    /// Every configured seat is occupied.
    #[error("room is full")]
    Full,
    /// Maximum registered room count reached.
    #[error("room registry is full")]
    RoomLimit,
    /// Bounded request or rate budget exhausted.
    #[error("admission rate or capacity limit")]
    Limited,
    /// Entropy, lock or internal ownership failure.
    #[error("room service unavailable")]
    Unavailable,
}
