use std::fmt;

use rand::TryRngCore;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

use super::AuthError;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct TokenHash(pub [u8; 32]);

/// A 256-bit opaque cookie credential; no serialization or printable secret.
#[derive(Clone)]
pub struct SessionToken(Zeroizing<String>);

impl fmt::Debug for SessionToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SessionToken([REDACTED])")
    }
}

impl SessionToken {
    pub(super) fn generate() -> Result<Self, AuthError> {
        let mut bytes = Zeroizing::new([0; 32]);
        rand::rngs::OsRng
            .try_fill_bytes(bytes.as_mut())
            .map_err(|_| AuthError::Unavailable)?;
        Ok(Self(Zeroizing::new(hex(bytes.as_ref()))))
    }

    /// Parses a cookie, never a public UUID or a query parameter.
    /// # Errors
    /// Rejects every encoding except 64 lowercase hexadecimal characters.
    pub fn parse(value: &str) -> Result<Self, AuthError> {
        if value.len() != 64
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(AuthError::Session);
        }
        Ok(Self(Zeroizing::new(value.to_owned())))
    }

    /// Exposes the credential solely for the cookie adapter.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }

    pub(super) fn hash(&self) -> TokenHash {
        TokenHash(
            Sha256::new()
                .chain_update(b"openholdem/session/v1:")
                .chain_update(self.0.as_bytes())
                .finalize()
                .into(),
        )
    }

    /// Derives a domain-separated CSRF proof, not a usable session credential.
    #[must_use]
    pub fn csrf(&self) -> CsrfToken {
        CsrfToken(hex(&Sha256::new()
            .chain_update(b"openholdem/csrf/v1:")
            .chain_update(self.0.as_bytes())
            .finalize()))
    }
}

/// CSRF proof returned only through same-origin session JSON.
pub struct CsrfToken(String);

impl fmt::Debug for CsrfToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("CsrfToken([REDACTED])")
    }
}

impl CsrfToken {
    /// Exposes the value for the CSRF response/header adapter, never logs or URLs.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }

    pub(super) fn matches(&self, supplied: &str) -> bool {
        bool::from(self.0.as_bytes().ct_eq(supplied.as_bytes()))
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 15])
        .map(|nibble| {
            char::from(if nibble < 10 {
                b'0' + nibble
            } else {
                b'a' + nibble - 10
            })
        })
        .collect()
}

pub(super) fn uuid() -> Result<uuid::Uuid, AuthError> {
    let mut bytes = [0; 16];
    rand::rngs::OsRng
        .try_fill_bytes(&mut bytes)
        .map_err(|_| AuthError::Unavailable)?;
    Ok(uuid::Builder::from_random_bytes(bytes).into_uuid())
}
