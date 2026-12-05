use std::{
    fmt::Debug,
    time::{SystemTime, UNIX_EPOCH},
};

use super::AuthError;

/// Trusted service clock; never populate timestamps from client input.
pub trait Clock: Debug + Send + Sync + 'static {
    /// Seconds since Unix epoch, in the persistent session range.
    /// # Errors
    /// Refuses clocks outside the representable session range.
    fn now(&self) -> Result<Timestamp, AuthError>;
}

/// Checked Unix seconds compatible with SQLite expiry constraints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Timestamp(pub(super) i64);

impl Timestamp {
    /// Exact trusted Unix seconds for persistence metadata.
    #[must_use]
    pub(crate) const fn seconds(self) -> i64 {
        self.0
    }

    /// Checks trusted clock seconds before arithmetic or persistence.
    /// # Errors
    /// Rejects values that cannot accommodate the seven-day absolute lifetime.
    pub fn new(seconds: u64) -> Result<Self, AuthError> {
        let seconds = i64::try_from(seconds).map_err(|_| AuthError::Unavailable)?;
        if seconds > i64::MAX - 604_800 {
            return Err(AuthError::Unavailable);
        }
        Ok(Self(seconds))
    }
}

/// Production wall clock for persistent expiration across process restart.
#[derive(Debug)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Result<Timestamp, AuthError> {
        Timestamp::new(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|_| AuthError::Unavailable)?
                .as_secs(),
        )
    }
}
