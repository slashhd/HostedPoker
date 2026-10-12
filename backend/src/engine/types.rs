//! Closed lifecycle vocabulary and bounded resource counts.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Default maximum buy-in; not the money storage ceiling.
pub const MAX_BUY_IN: u64 = 100_000;
/// Default circulating-value ceiling for exact custom solvers.
pub const MAX_ROOM_CIRCULATING_VALUE: u64 = 1_000_000;

/// NLHE betting street, independent of room lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Street {
    /// Betting following hole-card dealing.
    Preflop,
    /// Three community cards.
    Flop,
    /// Fourth community card.
    Turn,
    /// Fifth community card.
    River,
}

/// Room lifecycle, including the durable settlement gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RoomStatus {
    /// Before the first hand.
    Waiting,
    /// A hand is in progress.
    Playing,
    /// Frozen outcome awaits durable storage.
    Settling,
    /// Committed result is being displayed before continuation.
    ResultDisplay,
    /// Between hands with automatic continuation disabled.
    Paused,
    /// Pending outcome is retained after persistence retries fail.
    PersistenceFailed,
    /// Room no longer admits operations.
    Closed,
}

/// Dealt participant status; departures do not erase participation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlayerStatus {
    /// Participant can still act.
    Active,
    /// Contributions remain, but participant cannot win.
    Folded,
    /// Participant cannot act but retains showdown eligibility.
    AllIn,
}

/// Count rejected at its domain boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("count {value} must be between {minimum} and {maximum}")]
pub struct CountError {
    /// Rejected count.
    pub value: u32,
    /// Inclusive lower bound.
    pub minimum: u32,
    /// Inclusive upper bound.
    pub maximum: u32,
}

macro_rules! bounded_count {
    ($name:ident, $min:literal, $max:literal, $description:literal) => {
        #[doc = $description]
        #[derive(
            Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
        )]
        #[serde(try_from = "u32", into = "u32")]
        pub struct $name(u32);

        impl $name {
            /// Inclusive minimum.
            pub const MIN: u32 = $min;
            /// Inclusive maximum.
            pub const MAX: u32 = $max;

            /// Constructs a count within the resource limits.
            /// # Errors
            /// Returns [`CountError`] outside the inclusive limits.
            pub const fn new(value: u32) -> Result<Self, CountError> {
                if value < Self::MIN || value > Self::MAX {
                    Err(CountError {
                        value,
                        minimum: Self::MIN,
                        maximum: Self::MAX,
                    })
                } else {
                    Ok(Self(value))
                }
            }

            /// Returns the bounded numeric count.
            #[must_use]
            pub const fn value(self) -> u32 {
                self.0
            }
        }

        impl TryFrom<u32> for $name {
            type Error = CountError;
            fn try_from(value: u32) -> Result<Self, Self::Error> {
                Self::new(value)
            }
        }

        impl From<$name> for u32 {
            fn from(value: $name) -> Self {
                value.0
            }
        }
    };
}

bounded_count!(SeatCount, 2, 10, "Configured table seats.");
bounded_count!(
    DenominationCount,
    1,
    8,
    "Number of distinct chip denominations."
);
bounded_count!(RoomCount, 0, 128, "Number of simultaneously live rooms.");
bounded_count!(
    SolverTableCount,
    0,
    8,
    "Number of cached custom solver tables."
);
