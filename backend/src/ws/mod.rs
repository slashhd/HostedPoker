//! Bounded authenticated room admission foundations.

pub mod actor;
mod actor_members;
mod actor_state;
#[cfg(test)]
mod actor_tests;
pub mod admission;
pub mod clock;
pub mod commands;
mod creation;
pub mod game;
mod handle;
mod limits;
pub mod mailbox;
pub mod nlhe;
pub mod outbound;
mod ownership;
pub mod registry;
pub mod settings;
pub mod settlement_port;

pub use handle::{Admission, RoomHandle, RoomIdentity, SeatView};
