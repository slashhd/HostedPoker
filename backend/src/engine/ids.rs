//! Public identities are nominal UUID wrappers, never credentials.

use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

macro_rules! identity {
    ($name:ident, $other:ident, $description:literal) => {
        #[doc = $description]
        ///
        /// Identity categories cannot be assigned to one another.
        /// ```compile_fail,E0308
        #[doc = concat!("use openholdem_backend::engine::ids::{", stringify!($name), ", ", stringify!($other), "};")]
        #[doc = concat!("fn mix(value: ", stringify!($other), ") -> ", stringify!($name), " { value }")]
        /// ```
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(Uuid);

        impl $name {
            /// Wraps an explicitly supplied UUID without generating entropy.
            #[must_use]
            pub const fn from_uuid(value: Uuid) -> Self { Self(value) }

            /// Borrows the UUID for explicit storage or adapter use.
            #[must_use]
            pub const fn as_uuid(&self) -> &Uuid { &self.0 }
        }

        impl FromStr for $name {
            type Err = uuid::Error;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Uuid::parse_str(value).map(Self)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(formatter)
            }
        }
    };
}

identity!(
    PlayerId,
    UserId,
    "Stable registered or ephemeral guest player identity."
);
identity!(UserId, RoomId, "Registered account identity.");
identity!(RoomId, HandId, "Public room identity.");
identity!(HandId, TurnId, "Unique hand and settlement identity.");
identity!(TurnId, CommandId, "Unique action opportunity identity.");
identity!(CommandId, PlayerId, "Idempotent client command identity.");
