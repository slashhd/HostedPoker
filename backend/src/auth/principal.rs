use super::AuthError;
use crate::engine::ids::{PlayerId, UserId};

/// Public metadata derived exclusively from an authenticated session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Principal {
    /// Persistent account, with stable player identity.
    Registered {
        /// Persistent account key.
        user_id: UserId,
        /// Stable player key.
        player_id: PlayerId,
        /// Validated text; transport must escape it for its output context.
        display_name: String,
    },
    /// Ephemeral player; never insert into account/result tables.
    Guest {
        /// OS-generated player key.
        player_id: PlayerId,
        /// Server-chosen Guest- name.
        display_name: String,
    },
}

impl Principal {
    /// Extracts the stable or ephemeral membership key.
    #[must_use]
    pub const fn player_id(&self) -> PlayerId {
        match self {
            Self::Registered { player_id, .. } | Self::Guest { player_id, .. } => *player_id,
        }
    }
}

/// Normalized account lookup key, not an authentication credential.
#[derive(Debug)]
pub struct Username(pub(super) String);

impl Username {
    /// Parses 3-24 ASCII letters/digits/underscore, normalizing case once.
    /// # Errors
    /// Returns the generic credential error for invalid names.
    pub fn parse(value: &str) -> Result<Self, AuthError> {
        if !(3..=24).contains(&value.len())
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        {
            return Err(AuthError::Credentials);
        }
        Ok(Self(value.to_ascii_lowercase()))
    }
}

/// Validated display text. HTML escaping belongs at rendering, not in storage.
#[derive(Debug)]
pub struct DisplayName(pub(super) String);

impl DisplayName {
    /// Parses bounded text, refusing control characters.
    /// # Errors
    /// Rejects empty names and names longer than 32 Unicode characters.
    pub fn parse(value: &str) -> Result<Self, AuthError> {
        if value.len() > 128
            || !(1..=32).contains(&value.chars().count())
            || value.chars().any(char::is_control)
        {
            return Err(AuthError::Credentials);
        }
        Ok(Self(value.to_owned()))
    }
}
