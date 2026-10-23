//! Bounded authenticated room admission foundations.

pub mod actor;
mod actor_members;
mod actor_state;
#[cfg(test)]
mod actor_tests;
mod actor_transport;
mod admin;
pub mod admission;
pub mod clock;
mod codec;
pub mod commands;
mod connection;
mod creation;
mod delivery;
pub mod game;
mod handle;
pub mod handler;
mod limits;
mod lobby;
mod lobby_live;
pub mod lobby_parts;
pub mod mailbox;
pub mod nlhe;
pub mod nlhe_transport;
pub mod outbound;
mod ownership;
pub mod registry;
pub mod runtime;
pub mod settings;
pub mod settlement_port;
mod socket_budget;
pub mod transport;

pub use handle::{Admission, RoomHandle, RoomIdentity, SeatView};
