//! Bounded authenticated room admission foundations.

pub mod admission;
mod handle;
pub mod settings;

pub use handle::{Admission, RoomHandle, RoomIdentity, SeatView};
