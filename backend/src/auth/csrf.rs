use url::Url;

use super::{AuthError, SessionToken};

/// Explicit deployment choice; plaintext HTTP is never inferred from headers.
#[derive(Debug, Clone, Copy)]
pub enum TransportSecurity {
    /// Public deployments require TLS and host-prefixed Secure cookies.
    Https,
    /// Operator explicitly accepts cleartext local/LAN credentials.
    ExplicitLanHttp,
}

/// Exact configured browser origin and corresponding host-only cookie policy.
#[derive(Debug, Clone)]
pub struct RequestPolicy {
    origin: String,
    security: TransportSecurity,
}

impl RequestPolicy {
    /// Validates a `PUBLIC_URL` consisting only of a canonical HTTP(S) origin.
    /// # Errors
    /// Refuses credentials, paths, queries, fragments and scheme/mode mismatch.
    pub fn new(origin: &str, security: TransportSecurity) -> Result<Self, AuthError> {
        let url = Url::parse(origin).map_err(|_| AuthError::Configuration)?;
        let scheme = match security {
            TransportSecurity::Https => "https",
            TransportSecurity::ExplicitLanHttp => "http",
        };
        if url.scheme() != scheme
            || url.host_str().is_none()
            || url.origin().ascii_serialization() != origin
        {
            return Err(AuthError::Configuration);
        }
        Ok(Self {
            origin: origin.to_owned(),
            security,
        })
    }

    /// Warning the startup adapter must present whenever plaintext mode is used.
    #[must_use]
    pub const fn warning(&self) -> Option<&'static str> {
        match self.security {
            TransportSecurity::Https => None,
            TransportSecurity::ExplicitLanHttp => {
                Some("LAN HTTP exposes credentials to the network; never use for public deployment")
            }
        }
    }

    /// Checks the sole configured origin; Host/Forwarded headers confer no trust.
    /// # Errors
    /// Refuses missing, null, multiple or merely same-site origins.
    pub fn check_origin(&self, origin: &str) -> Result<(), AuthError> {
        if origin != self.origin {
            return Err(AuthError::Request);
        }
        Ok(())
    }

    pub(super) fn check(&self, proof: &MutationProof) -> Result<(), AuthError> {
        self.check_origin(&proof.origin)?;
        if !matches!(
            proof.content_type.as_str(),
            "application/json" | "application/json; charset=utf-8"
        ) || !proof.token.csrf().matches(&proof.csrf)
        {
            return Err(AuthError::Request);
        }
        Ok(())
    }

    pub(crate) fn checked_token(&self, proof: MutationProof) -> Result<SessionToken, AuthError> {
        self.check(&proof)?;
        Ok(proof.token)
    }

    /// Builds a host-only cookie. The returned secret-bearing string must not be logged.
    #[must_use]
    pub fn cookie(&self, token: &SessionToken) -> String {
        format!(
            "{}={}; Path=/; HttpOnly; SameSite=Strict{}",
            self.name(),
            token.expose(),
            self.secure()
        )
    }

    /// Clears the exact cookie configured for this deployment.
    #[must_use]
    pub fn clear_cookie(&self) -> String {
        format!(
            "{}=; Max-Age=0; Path=/; HttpOnly; SameSite=Strict{}",
            self.name(),
            self.secure()
        )
    }

    const fn name(&self) -> &'static str {
        match self.security {
            TransportSecurity::Https => "__Host-openholdem",
            TransportSecurity::ExplicitLanHttp => "openholdem",
        }
    }

    const fn secure(&self) -> &'static str {
        match self.security {
            TransportSecurity::Https => "; Secure",
            TransportSecurity::ExplicitLanHttp => "",
        }
    }
}

/// Owned bounded mutation security inputs; construction does not authorize use.
pub struct MutationProof {
    pub(super) token: SessionToken,
    origin: String,
    content_type: String,
    csrf: String,
}

impl std::fmt::Debug for MutationProof {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("MutationProof([REDACTED])")
    }
}

impl MutationProof {
    /// Copies bounded header values; duplicate headers must be rejected by transport.
    /// # Errors
    /// Refuses excessive header sizes before queueing an auth job.
    pub fn new(token: SessionToken, headers: [&str; 3]) -> Result<Self, AuthError> {
        let [origin, content_type, csrf] = headers;
        if origin.len() > 512 || content_type.len() > 64 || csrf.len() > 64 {
            return Err(AuthError::Request);
        }
        Ok(Self {
            token,
            origin: origin.to_owned(),
            content_type: content_type.to_owned(),
            csrf: csrf.to_owned(),
        })
    }
}
