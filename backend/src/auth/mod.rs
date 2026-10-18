//! Bounded authentication services, independent of HTTP routing and room actors.

mod clock;
mod csrf;
mod error;
mod leases;
mod limits;
mod mutations;
mod passwords;
mod principal;
mod service;
mod sessions;
mod store;
mod supervisor;
mod tokens;

#[cfg(test)]
#[path = "../../tests/support/database.rs"]
pub(crate) mod test_database;

pub use clock::{Clock, SystemClock, Timestamp};
pub use csrf::{MutationProof, RequestPolicy, TransportSecurity};
pub use error::AuthError;
pub use leases::{SeatLease, SessionLease};
pub use mutations::Mutation;
pub use passwords::{Password, PasswordHash, Passwords};
pub use principal::{DisplayName, Principal, Username};
pub use service::{AuthMutation, AuthRuntime, AuthService};
pub use sessions::Session;
pub use tokens::{CsrfToken, SessionToken};
