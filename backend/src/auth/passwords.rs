use std::fmt;

use argon2::{Algorithm, Argon2, Params, PasswordHasher, PasswordVerifier, Version, password_hash};
use rand::TryRngCore;
use tokio::sync::Semaphore;
use zeroize::Zeroizing;

use super::AuthError;

static WORKERS: Workers = Workers::new();

struct Workers {
    hashes: Semaphore,
    jobs: Semaphore,
}

impl Workers {
    const fn new() -> Self {
        Self {
            hashes: Semaphore::const_new(4),
            jobs: Semaphore::const_new(128),
        }
    }

    async fn run<Value: Send + 'static>(
        &'static self,
        operation: impl FnOnce() -> Result<Value, AuthError> + Send + 'static,
    ) -> Result<Value, AuthError> {
        let job = self.jobs.try_acquire().map_err(|_| AuthError::Limited)?;
        let hash = self
            .hashes
            .acquire()
            .await
            .map_err(|_| AuthError::Unavailable)?;
        tokio::task::spawn_blocking(move || {
            let (_job, _hash) = (job, hash);
            operation()
        })
        .await
        .map_err(|_| AuthError::Unavailable)?
    }
}

/// Validated password, zeroed on drop and never printable.
pub struct Password(Zeroizing<String>);

impl fmt::Debug for Password {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Password([REDACTED])")
    }
}

impl Password {
    /// Parses an account password of 12 through 128 Unicode characters.
    /// # Errors
    /// Rejects invalid length, NUL and oversized UTF-8 input before allocating.
    pub fn account(value: &str) -> Result<Self, AuthError> {
        Self::parse(value, 12)
    }

    /// Parses a room admission password of 8 through 128 characters.
    /// # Errors
    /// Rejects invalid length, NUL and oversized UTF-8 input.
    pub fn room(value: &str) -> Result<Self, AuthError> {
        Self::parse(value, 8)
    }

    fn parse(value: &str, minimum: usize) -> Result<Self, AuthError> {
        if value.len() > 512
            || value.contains('\0')
            || !(minimum..=128).contains(&value.chars().count())
        {
            return Err(AuthError::Credentials);
        }
        Ok(Self(Zeroizing::new(value.to_owned())))
    }
}

/// PHC value whose algorithm, costs, salt and output were checked before use.
pub struct PasswordHash(String);

impl fmt::Debug for PasswordHash {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("PasswordHash([REDACTED])")
    }
}

impl PasswordHash {
    /// Parses only the supported, resource-bounded Argon2id profile.
    /// # Errors
    /// Refuses malformed PHC and all profiles other than m=19456,t=2,p=1.
    pub fn parse(value: &str) -> Result<Self, AuthError> {
        if value.len() > 256 {
            return Err(AuthError::Credentials);
        }
        let parsed = password_hash::PasswordHash::new(value).map_err(|_| AuthError::Credentials)?;
        if parsed.algorithm.as_str() != "argon2id"
            || parsed.version != Some(19)
            || parsed.params.get_decimal("m") != Some(19_456)
            || parsed.params.get_decimal("t") != Some(2)
            || parsed.params.get_decimal("p") != Some(1)
            || parsed.params.iter().count() != 3
            || parsed.hash.is_none_or(|hash| hash.len() != 32)
        {
            return Err(AuthError::Credentials);
        }
        let mut salt = [0; 64];
        let salt = parsed
            .salt
            .ok_or(AuthError::Credentials)?
            .decode_b64(&mut salt)
            .map_err(|_| AuthError::Credentials)?;
        if salt.len() != 16 {
            return Err(AuthError::Credentials);
        }
        Ok(Self(value.to_owned()))
    }

    /// Exposes the PHC exclusively for persistence; never log this value.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

/// Process-wide password worker limits shared with later room admission.
#[derive(Debug)]
pub struct Passwords;

impl Passwords {
    /// Hashes off-runtime with fresh OS entropy and the bounded Argon2id profile.
    /// # Errors
    /// Refuses excess jobs, entropy failure or failed blocking work.
    /// # Cancel Safety
    /// Both permits move into blocking work and survive requester cancellation.
    pub async fn hash(password: Password) -> Result<PasswordHash, AuthError> {
        WORKERS
            .run(move || {
                let mut salt = [0; 16];
                rand::rngs::OsRng
                    .try_fill_bytes(&mut salt)
                    .map_err(|_| AuthError::Unavailable)?;
                let salt = password_hash::SaltString::encode_b64(&salt)
                    .map_err(|_| AuthError::Unavailable)?;
                let phc = algorithm()?
                    .hash_password(password.0.as_bytes(), &salt)
                    .map_err(|_| AuthError::Unavailable)?
                    .to_string();
                PasswordHash::parse(&phc)
            })
            .await
    }

    /// Verifies only an already bounded PHC, off-runtime.
    /// # Errors
    /// Returns the same credential error for all password mismatches.
    /// # Cancel Safety
    /// Active work retains both permits until the blocking job finishes.
    pub async fn verify(password: Password, stored: PasswordHash) -> Result<(), AuthError> {
        WORKERS
            .run(move || {
                let parsed = password_hash::PasswordHash::new(&stored.0)
                    .map_err(|_| AuthError::Credentials)?;
                algorithm()?
                    .verify_password(password.0.as_bytes(), &parsed)
                    .map_err(|_| AuthError::Credentials)
            })
            .await
    }
}

fn algorithm() -> Result<Argon2<'static>, AuthError> {
    let parameters = Params::new(19_456, 2, 1, Some(32)).map_err(|_| AuthError::Unavailable)?;
    Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, parameters))
}

#[cfg(test)]
#[path = "password_worker_tests.rs"]
mod tests;
