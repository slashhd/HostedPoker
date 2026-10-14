//! Wire-only schema/TypeScript metadata around checked domain primitives.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::engine::{ids, money};

/// Malformed or noncanonical scalar input; deliberately omits the input value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("invalid canonical wire scalar")]
pub struct InvalidScalar;

macro_rules! scalar {
    ($name:ident, $domain:ty, $brand:literal, $schema:expr) => {
        #[doc = concat!("Canonical wire representation of `", stringify!($name), "`.")]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
        #[serde(try_from = "String", into = "String")]
        #[ts(type = $brand)]
        pub struct $name(#[doc = "Checked domain value."] pub $domain);

        impl TryFrom<String> for $name {
            type Error = InvalidScalar;
            fn try_from(text: String) -> Result<Self, Self::Error> {
                let value: $domain = text.parse().map_err(|_| InvalidScalar)?;
                if value.to_string() != text {
                    return Err(InvalidScalar);
                }
                Ok(Self(value))
            }
        }
        impl From<$name> for String {
            fn from(value: $name) -> Self {
                value.0.to_string()
            }
        }
        impl From<$domain> for $name {
            fn from(value: $domain) -> Self {
                Self(value)
            }
        }
        impl JsonSchema for $name {
            fn schema_name() -> Cow<'static, str> {
                stringify!($name).into()
            }
            fn json_schema(_: &mut SchemaGenerator) -> Schema {
                $schema
            }
        }
    };
}

fn uuid_schema() -> Schema {
    json_schema!({"type": "string", "pattern": "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$"})
}

fn decimal_schema(maximum: u64, signed: bool) -> Schema {
    let ceiling = maximum.to_string();
    let mut alternatives = vec![format!("[1-9][0-9]{{0,{}}}", ceiling.len() - 2)];
    for (index, digit) in ceiling.bytes().enumerate() {
        let minimum = if index == 0 { b'1' } else { b'0' };
        if digit > minimum {
            alternatives.push(format!(
                "{}[{}-{}][0-9]{{{}}}",
                &ceiling[..index],
                char::from(minimum),
                char::from(digit - 1),
                ceiling.len() - index - 1
            ));
        }
    }
    alternatives.push(ceiling);
    let sign = if signed { "-?" } else { "" };
    let pattern = format!("^(0|{sign}({}))$", alternatives.join("|"));
    json_schema!({"type": "string", "pattern": pattern})
}

scalar!(
    PlayerId,
    ids::PlayerId,
    "string & { readonly __brand: 'PlayerId' }",
    uuid_schema()
);
scalar!(
    UserId,
    ids::UserId,
    "string & { readonly __brand: 'UserId' }",
    uuid_schema()
);
scalar!(
    RoomId,
    ids::RoomId,
    "string & { readonly __brand: 'RoomId' }",
    uuid_schema()
);
scalar!(
    HandId,
    ids::HandId,
    "string & { readonly __brand: 'HandId' }",
    uuid_schema()
);
scalar!(
    TurnId,
    ids::TurnId,
    "string & { readonly __brand: 'TurnId' }",
    uuid_schema()
);
scalar!(
    CommandId,
    ids::CommandId,
    "string & { readonly __brand: 'CommandId' }",
    uuid_schema()
);
scalar!(
    IncarnationId,
    uuid::Uuid,
    "string & { readonly __brand: 'IncarnationId' }",
    uuid_schema()
);
scalar!(
    MovementId,
    uuid::Uuid,
    "string & { readonly __brand: 'MovementId' }",
    uuid_schema()
);
scalar!(
    ChipAmount,
    money::ChipAmount,
    "string & { readonly __brand: 'ChipAmount' }",
    decimal_schema(money::ChipAmount::MAX.value(), false)
);
scalar!(
    NetDelta,
    money::NetDelta,
    "string & { readonly __brand: 'NetDelta' }",
    decimal_schema(money::ChipAmount::MAX.value(), true)
);
scalar!(
    Counter,
    money::Counter,
    "string & { readonly __brand: 'Counter' }",
    decimal_schema(u64::MAX, false)
);
scalar!(
    Revision,
    money::Revision,
    "string & { readonly __brand: 'Revision' }",
    decimal_schema(u64::MAX, false)
);
scalar!(
    UnixMillis,
    money::Counter,
    "string & { readonly __brand: 'UnixMillis' }",
    decimal_schema(u64::MAX, false)
);
