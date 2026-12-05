use super::settings::{RoomSettings, RoomSettingsInput, SettingsError};
use crate::{
    engine::chips::BuyInBounds,
    protocol::dto::settings::{self, ChipMode, TurnTimer},
};

#[derive(Debug, thiserror::Error)]
pub enum SettingsInputError {
    #[error("numeric settings cannot enable visuals")]
    NumericVisuals,
    #[error(transparent)]
    Settings(#[from] SettingsError),
}

pub fn convert(settings: settings::RoomSettings) -> Result<RoomSettings, SettingsInputError> {
    let custom = match settings.chip_mode {
        ChipMode::Numeric {} => {
            if settings.visuals_enabled {
                return Err(SettingsInputError::NumericVisuals);
            }
            None
        }
        ChipMode::Automatic {} => None,
        ChipMode::Custom { starting_inventory } => Some(
            starting_inventory
                .into_iter()
                .map(|chip| (chip.denomination.0.value(), u32::from(chip.count)))
                .collect(),
        ),
    };
    let timer_seconds = match settings.timer {
        TurnTimer::Seconds15 {} => 15,
        TurnTimer::Seconds30 {} => 30,
        TurnTimer::Seconds60 {} => 60,
        TurnTimer::Custom { seconds } => seconds,
    };
    Ok(RoomSettings::parse(RoomSettingsInput {
        name: settings.name,
        seats: u32::from(settings.seats),
        bounds: BuyInBounds {
            small_blind: settings.small_blind.0,
            big_blind: settings.big_blind.0,
            minimum: settings.min_buy_in.0,
            starting: settings.starting_stack.0,
            maximum: settings.max_buy_in.0,
        },
        timer_seconds,
        visuals: settings.visuals_enabled,
        custom,
    })?)
}
