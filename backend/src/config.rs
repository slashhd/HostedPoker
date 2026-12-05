//! Listen address configuration for the HTTP launcher.

use std::net::{Ipv4Addr, SocketAddr};

/// Network settings for the local server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Configuration {
    /// Address the HTTP server binds to.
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
