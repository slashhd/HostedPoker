//! Bounded numeric wire values; exact large quantities live in scalars.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::scalars::InvalidScalar;

macro_rules! count {
    ($name:ident, $minimum:expr, $maximum:expr, $ts:literal) => {
        #[doc = concat!("Bounded numeric wire value `", stringify!($name), "`.")]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
        #[serde(try_from = "u32", into = "u32")]
        #[ts(type = $ts)]
        pub struct $name(u32);
        impl TryFrom<u32> for $name {
            type Error = InvalidScalar;
            fn try_from(value: u32) -> Result<Self, Self::Error> {
                if ($minimum..=$maximum).contains(&value) { Ok(Self(value)) }
                else { Err(InvalidScalar) }
            }
        }
        impl From<$name> for u32 {
            fn from(value: $name) -> Self { value.0 }
        }
        impl JsonSchema for $name {
            fn schema_name() -> Cow<'static, str> { stringify!($name).into() }
            fn json_schema(_: &mut SchemaGenerator) -> Schema {
                json_schema!({"type": "integer", "minimum": $minimum, "maximum": $maximum})
            }
        }
    };
}

count!(ProtocolVersion, 1, 1, "1");
count!(
    LobbyPartIndex,
    0,
    127,
    "number & { readonly __brand: 'LobbyPartIndex' }"
);
count!(
    LobbyPartCount,
    1,
    128,
    "number & { readonly __brand: 'LobbyPartCount' }"
);
count!(
    LobbyRoomCount,
    0,
    128,
    "number & { readonly __brand: 'LobbyRoomCount' }"
);
count!(
    SeatCount,
    2,
    10,
    "number & { readonly __brand: 'SeatCount' }"
);
count!(
    SeatIndex,
    0,
    9,
    "number & { readonly __brand: 'SeatIndex' }"
);
count!(
    ChipCount,
    0,
    u32::MAX,
    "number & { readonly __brand: 'ChipCount' }"
);
count!(
    OccupiedSeats,
    0,
    10,
    "number & { readonly __brand: 'OccupiedSeats' }"
);

/// The only major version understood by this contract.
pub const V1: ProtocolVersion = ProtocolVersion(1);
