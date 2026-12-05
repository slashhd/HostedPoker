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

pub(super) fn valid_duration(seconds: u32) -> bool {
    (1..=600).contains(&seconds)
}

pub(super) fn deadline(now: Instant, seconds: u32) -> Option<Instant> {
    if !valid_duration(seconds) {
        return None;
    }
    now.checked_add(Duration::from_secs(u64::from(seconds)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deadline_uses_exact_whole_seconds_including_custom_durations() {
        let now = Instant::now();
        for seconds in [1, 15, 30, 45, 60, 61, 600] {
            assert_eq!(
                deadline(now, seconds),
                now.checked_add(Duration::from_secs(u64::from(seconds)))
            );
        }
    }

    #[test]
    fn deadline_rejects_out_of_range_durations() {
        let now = Instant::now();
        for seconds in [0, 601, u32::MAX] {
            assert_eq!(deadline(now, seconds), None);
        }
    }
}
