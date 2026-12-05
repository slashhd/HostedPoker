//! Checked room settings for creation and sole-admin pre-first-hand replacement.

use crate::engine::{
    chips::{BuyInBounds, ChipConfig, ChipError, CirculatingCap, Denominations},
    types::SeatCount,
};
use thiserror::Error;

/// Untrusted creation settings. Passwords are parsed separately by `auth::Password`.
#[derive(Debug, Clone)]
pub struct RoomSettingsInput {
    /// Display name, one through 64 characters.
    pub name: String,
    /// Stable seat capacity, two through ten.
    pub seats: u32,
    /// Integer blinds and buy-in interval.
    pub bounds: BuyInBounds,
    /// Offered action timeout in seconds.
    pub timer_seconds: u32,
    /// Whether physical inventories are exposed to players.
    pub visuals: bool,
    /// None selects automatic distribution; Some preserves exact custom counts.
    pub custom: Option<Vec<(u64, u32)>>,
}

impl RoomSettingsInput {
    /// Standard C-4 settings with the required caller-supplied name.
    /// # Errors
    /// Reports invalid checked amount construction.
    pub fn defaults(name: &str) -> Result<Self, SettingsError> {
        use crate::engine::money::ChipAmount;
        Ok(Self {
            name: name.to_owned(),
            seats: 6,
            bounds: BuyInBounds {
                small_blind: ChipAmount::new(10).map_err(ChipError::from)?,
                big_blind: ChipAmount::new(20).map_err(ChipError::from)?,
                minimum: ChipAmount::new(1000).map_err(ChipError::from)?,
                starting: ChipAmount::new(2000).map_err(ChipError::from)?,
                maximum: ChipAmount::new(10_000).map_err(ChipError::from)?,
            },
            timer_seconds: 30,
            visuals: true,
            custom: None,
        })
    }
}

/// Invalid creation settings never reach registry state.
#[derive(Debug, Error)]
pub enum SettingsError {
    /// Name contains NUL or falls outside the character/UTF-8 bound.
    #[error("invalid room name")]
    Name,
    /// Invalid capacity or unsupported timeout.
    #[error("invalid room capacity or timer")]
    Layout,
    /// Exact chip validation rejected the configuration.
    #[error(transparent)]
    Chips(#[from] ChipError),
}

/// Validated immutable configuration; no mutable authority is exported.
#[derive(Debug, Clone)]
pub struct RoomSettings {
    name: String,
    seats: SeatCount,
    timer_seconds: u32,
    visuals: bool,
    pub(super) chips: ChipConfig,
    pub(super) custom: Option<Denominations>,
}

impl RoomSettings {
    /// Parses all C-2/C-4 settings before any worker or membership grant.
    /// # Errors
    /// Rejects malformed names, capacity, timers, blinds, bounds and templates.
    pub fn parse(input: RoomSettingsInput) -> Result<Self, SettingsError> {
        if input.name.len() > 256
            || input.name.contains('\0')
            || !(1..=64).contains(&input.name.chars().count())
        {
            return Err(SettingsError::Name);
        }
        let seats = SeatCount::new(input.seats).map_err(|_| SettingsError::Layout)?;
        if !super::clock::valid_duration(input.timer_seconds) {
            return Err(SettingsError::Layout);
        }
        let cap = CirculatingCap::new(1_000_000)?;
        let (chips, custom) = match input.custom {
            None => (ChipConfig::automatic(input.bounds, cap)?, None),
            Some(template) => {
                let chips = ChipConfig::custom(input.bounds, &template, cap)?;
                let inventory = chips.admit(
                    chips.bounds().starting,
                    crate::engine::money::ChipAmount::ZERO,
                )?;
                (chips, Some(inventory.denominations().clone()))
            }
        };
        Ok(Self {
            name: input.name,
            seats,
            timer_seconds: input.timer_seconds,
            visuals: input.visuals,
            chips,
            custom,
        })
    }

    /// Validated display name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Maximum occupied seats.
    #[must_use]
    pub const fn seats(&self) -> SeatCount {
        self.seats
    }

    /// Effective buy-in bounds, fixed for custom templates.
    #[must_use]
    pub const fn bounds(&self) -> BuyInBounds {
        self.chips.bounds()
    }

    /// Validated admission policy, including the exact custom inventory template.
    #[must_use]
    pub const fn chip_config(&self) -> &ChipConfig {
        &self.chips
    }

    /// Server action timeout.
    #[must_use]
    pub const fn timer_seconds(&self) -> u32 {
        self.timer_seconds
    }

    /// Physical-chip presentation policy.
    #[must_use]
    pub const fn visuals(&self) -> bool {
        self.visuals
    }
}
