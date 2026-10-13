//! Exact chip value boundaries and synchronous virtual-bank arithmetic.

mod change;
mod denominations;
mod error;

pub use change::ChangeTable;
pub use denominations::{CirculatingCap, Denominations};
pub use error::ChipError;
