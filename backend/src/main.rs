//! Foundation executable; service startup is implemented in later tasks.

use openholdem_backend::config::{Configuration, ConfigurationError};

fn main() -> Result<(), ConfigurationError> {
    Configuration::default().validate()
}
