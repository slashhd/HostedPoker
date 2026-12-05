//! Smoke tests for the server's listen address configuration.

use std::net::{Ipv4Addr, SocketAddr};

use openholdem_backend::config::{Configuration, ConfigurationError};

#[test]
fn configuration_defaults_are_valid() {
    let configuration = Configuration::default();

    let result = configuration.validate();

    assert_eq!(result, Ok(()));
    assert!(configuration.listen_address.ip().is_loopback());
}

#[test]
fn ephemeral_listen_port_is_rejected() {
    let configuration = Configuration {
        listen_address: SocketAddr::from((Ipv4Addr::LOCALHOST, 0)),
    };

    let result = configuration.validate();

    assert_eq!(result, Err(ConfigurationError::EphemeralPort));
}
