//! Bounded authenticated room admission foundations.

pub mod admission;
mod creation;
mod handle;
mod limits;
pub mod registry;
pub mod settings;

pub use handle::{Admission, RoomHandle, RoomIdentity, SeatView};
