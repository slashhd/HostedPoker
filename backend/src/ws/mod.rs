//! Bounded authenticated room admission foundations.

pub mod actor;
mod actor_close;
mod actor_departure;
mod actor_drain;
mod actor_members;
mod actor_settings;
mod actor_settlement;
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
mod delivery_binding;
pub mod game;
mod handle;
pub mod handler;
mod limits;
mod lobby;
mod lobby_live;
pub mod lobby_parts;
pub mod mailbox;
mod mailbox_settings;
pub mod nlhe;
pub mod nlhe_transport;
pub mod outbound;
mod ownership;
mod prepared_settings;
mod presence;
pub mod registry;
pub mod runtime;
pub mod settings;
pub mod settlement_port;
mod socket_budget;
pub mod transport;

pub use handle::{Admission, RoomHandle, RoomIdentity, SeatView};
pub use prepared_settings::PreparedSettings;
