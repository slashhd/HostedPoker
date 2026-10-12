//! Minimal startup configuration for the executable foundation.

use std::net::{Ipv4Addr, SocketAddr};

/// Startup settings; no game or persistence settings are defined here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Configuration {
    /// Address reserved for the future HTTP service.
    pub listen_address: SocketAddr,
}

/// Startup configuration failures.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ConfigurationError {
    /// A stable service address cannot use an ephemeral port.
    #[error("listen address must have a nonzero port")]
    EphemeralPort,
}

impl Default for Configuration {
    fn default() -> Self {
        Self {
            listen_address: SocketAddr::from((Ipv4Addr::LOCALHOST, 3000)),
        }
    }
}

impl Configuration {
    /// Check startup settings before invoking service adapters.
    ///
    /// # Errors
    /// Returns `ConfigurationError::EphemeralPort` when the listen port is zero.
    pub const fn validate(&self) -> Result<(), ConfigurationError> {
        if self.listen_address.port() == 0 {
            return Err(ConfigurationError::EphemeralPort);
        }
        Ok(())
    }
}
