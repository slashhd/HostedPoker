//! Bounded authentication services, independent of HTTP routing and room actors.

mod clock;
mod error;

#[cfg(test)]
#[path = "../../tests/support/database.rs"]
mod test_database;

pub use clock::{Clock, SystemClock, Timestamp};
pub use error::AuthError;
