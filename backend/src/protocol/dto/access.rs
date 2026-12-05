//! Room access intent and the member-only public projection.

/// Explicit password intent; Debug never exposes the supplied secret.
#[derive(
    Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema, ts_rs::TS,
)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum PasswordUpdate {
    /// Preserve the existing password.
    Keep {},
    /// Remove password protection.
    Remove {},
    /// Replace the password after bounded worker hashing.
    Set {
        /// Input only; never included in a room projection.
        value: String,
    },
}

impl std::fmt::Debug for PasswordUpdate {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Keep {} => "Keep",
            Self::Remove {} => "Remove",
            Self::Set { .. } => "Set([REDACTED])",
        })
    }
}
wire_struct!(RoomAccessUpdate, "Access replacement applied atomically with room settings.", {
    hidden: bool, password: PasswordUpdate,
});
wire_struct!(RoomAccess, "Access metadata visible only to authenticated room members.", {
    code: String, hidden: bool, locked: bool,
});
