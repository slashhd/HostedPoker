//! Checked exact quantities with canonical decimal-string serialization.

use std::{fmt, str::FromStr};

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use thiserror::Error;

/// Failure to construct, parse or calculate an exact quantity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum MoneyError {
    /// Value exceeds the quantity's representable domain.
    #[error("quantity is outside its permitted range")]
    OutOfRange,
    /// Decimal text is not the canonical integer representation.
    #[error("quantity must be a canonical decimal integer")]
    MalformedDecimal,
    /// Addition or multiplication exceeds the permitted maximum.
    #[error("quantity arithmetic overflow")]
    Overflow,
    /// Subtraction would produce a negative unsigned quantity.
    #[error("quantity arithmetic underflow")]
    Underflow,
}

macro_rules! decimal_wire {
    ($name:ident, $raw:ty, $constructor:expr) => {
        impl FromStr for $name {
            type Err = MoneyError;

            fn from_str(text: &str) -> Result<Self, Self::Err> {
                let value = text.parse::<$raw>().map_err(|_| MoneyError::OutOfRange)?;
                if value.to_string() != text {
                    return Err(MoneyError::MalformedDecimal);
                }
                ($constructor)(value)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(formatter)
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.collect_str(self)
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                String::deserialize(deserializer)?
                    .parse()
                    .map_err(serde::de::Error::custom)
            }
        }
    };
}

/// Unsigned chip units bounded by SQLite's signed INTEGER maximum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChipAmount(u64);

impl ChipAmount {
    /// Empty stack or contribution.
    pub const ZERO: Self = Self(0);
    /// Storage ceiling, independent of buy-in or solver business caps.
    pub const MAX: Self = Self(9_223_372_036_854_775_807);

    /// Constructs an amount within the storage domain.
    /// # Errors
    /// Returns [`MoneyError::OutOfRange`] above [`Self::MAX`].
    pub const fn new(value: u64) -> Result<Self, MoneyError> {
        if value > Self::MAX.0 {
            Err(MoneyError::OutOfRange)
        } else {
            Ok(Self(value))
        }
    }

    /// Returns exact integer units.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }

    /// Adds units without wrapping or clamping.
    /// # Errors
    /// Returns [`MoneyError::Overflow`] above the storage ceiling.
    pub fn checked_add(self, other: Self) -> Result<Self, MoneyError> {
        let value = self.0.checked_add(other.0).ok_or(MoneyError::Overflow)?;
        Self::new(value).map_err(|_| MoneyError::Overflow)
    }

    /// Subtracts units without wrapping or clamping.
    /// # Errors
    /// Returns [`MoneyError::Underflow`] when the debit exceeds this amount.
    pub fn checked_sub(self, other: Self) -> Result<Self, MoneyError> {
        self.0
            .checked_sub(other.0)
            .map(Self)
            .ok_or(MoneyError::Underflow)
    }

    /// Multiplies units by an integer count.
    /// # Errors
    /// Returns [`MoneyError::Overflow`] above the storage ceiling.
    pub fn checked_mul(self, count: u64) -> Result<Self, MoneyError> {
        let value = self.0.checked_mul(count).ok_or(MoneyError::Overflow)?;
        Self::new(value).map_err(|_| MoneyError::Overflow)
    }
}

impl TryFrom<u64> for ChipAmount {
    type Error = MoneyError;
    fn try_from(value: u64) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

decimal_wire!(ChipAmount, u64, Self::new);

/// Signed per-hand end-stack minus start-stack, bounded by chip magnitudes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NetDelta(i64);

impl NetDelta {
    /// Constructs a signed per-hand result.
    /// # Errors
    /// Returns [`MoneyError::OutOfRange`] for `i64::MIN`, whose magnitude exceeds a stack.
    pub const fn new(value: i64) -> Result<Self, MoneyError> {
        if value == i64::MIN {
            Err(MoneyError::OutOfRange)
        } else {
            Ok(Self(value))
        }
    }

    /// Computes end-stack minus start-stack with checked conversions.
    /// # Errors
    /// Returns [`MoneyError::OutOfRange`] if an input cannot fit signed storage.
    pub fn between(start: ChipAmount, end: ChipAmount) -> Result<Self, MoneyError> {
        let start = i64::try_from(start.value()).map_err(|_| MoneyError::OutOfRange)?;
        let end = i64::try_from(end.value()).map_err(|_| MoneyError::OutOfRange)?;
        end.checked_sub(start)
            .ok_or(MoneyError::Overflow)
            .and_then(Self::new)
    }

    /// Returns the exact signed net units.
    #[must_use]
    pub const fn value(self) -> i64 {
        self.0
    }
}

decimal_wire!(NetDelta, i64, Self::new);

/// Historical counter encoded as a decimal string, not a bounded UI count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Counter(u64);

impl Counter {
    /// Constructs an exact counter across the full u64 range.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the exact count.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }

    /// Adds counters without wrapping.
    /// # Errors
    /// Returns [`MoneyError::Overflow`] above `u64::MAX`.
    pub fn checked_add(self, other: Self) -> Result<Self, MoneyError> {
        self.0
            .checked_add(other.0)
            .map(Self)
            .ok_or(MoneyError::Overflow)
    }
}

decimal_wire!(Counter, u64, |value| Ok(Self::new(value)));

/// Monotonic wire revision encoded exactly over the full u64 range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Revision(u64);

impl Revision {
    /// Constructs a revision without lossy number conversion.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the exact revision.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }

    /// Advances by one without wrapping.
    /// # Errors
    /// Returns [`MoneyError::Overflow`] at `u64::MAX`.
    pub fn checked_next(self) -> Result<Self, MoneyError> {
        self.0.checked_add(1).map(Self).ok_or(MoneyError::Overflow)
    }
}

decimal_wire!(Revision, u64, |value| Ok(Self::new(value)));
