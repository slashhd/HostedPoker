//! Trusted monotonic clock injection; wall time never authorizes a wager.

use std::{fmt::Debug, time::Duration};
use tokio::time::Instant;

/// Trusted startup dependency, not a client-selectable clock.
pub trait MonotonicClock: Debug + Send + Sync {
    /// Returns a nondecreasing instant in Tokio's timer coordinate space.
    fn now(&self) -> Instant;
}

/// Production monotonic time, also compatible with Tokio paused-time tests.
#[derive(Debug)]
pub struct TokioClock;

impl MonotonicClock for TokioClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

pub(super) fn deadline(now: Instant, seconds: u32) -> Option<Instant> {
    match seconds {
        15 | 30 | 60 => now.checked_add(Duration::from_secs(u64::from(seconds))),
        _ => None,
    }
}
