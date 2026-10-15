//! Bounded authentication services, independent of HTTP routing and room actors.

mod clock;
mod csrf;
mod error;
mod passwords;
mod principal;
mod store;
mod tokens;

#[cfg(test)]
#[path = "../../tests/support/database.rs"]
mod test_database;

pub use clock::{Clock, SystemClock, Timestamp};
pub use csrf::{MutationProof, RequestPolicy, TransportSecurity};
pub use error::AuthError;
pub use passwords::{Password, PasswordHash, Passwords};
pub use principal::{DisplayName, Principal, Username};
pub use tokens::{CsrfToken, SessionToken};
