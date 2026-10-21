/// Sanitized failures; never include credentials, SQL parameters or usernames.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AuthError {
    /// Credentials or account creation could not be accepted.
    #[error("credentials could not be accepted")]
    Credentials,
    /// No current authenticated session.
    #[error("session is invalid or expired")]
    Session,
    /// The request does not satisfy origin, content type or CSRF policy.
    #[error("request security policy rejected the request")]
    Request,
    /// Leave the existing seat before changing principal.
    #[error("principal has an active seat")]
    Seated,
    /// A finite service or rate limit has been reached.
    #[error("authentication capacity exceeded")]
    Limited,
    /// Idempotent session metadata could not be written; no authority was granted or renewed.
    #[error("session maintenance storage unavailable")]
    MaintenanceUnavailable,
    /// Persistent state could not be resolved safely.
    #[error("authentication service unavailable")]
    Unavailable,
    /// Invalid deployment origin or insecure deployment mode.
    #[error("invalid authentication deployment policy")]
    Configuration,
}
