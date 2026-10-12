//! Exact chip value boundaries and synchronous virtual-bank arithmetic.

mod denominations;
mod error;

pub use denominations::{CirculatingCap, Denominations};
pub use error::ChipError;
