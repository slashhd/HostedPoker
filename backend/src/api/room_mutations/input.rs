use crate::{
    api::error::ApiError,
    auth::Password,
    engine::chips::BuyInBounds,
    protocol::{
        dto::{
            rest::RestRequest,
            settings::{ChipMode, TurnTimer},
        },
        errors::ProtocolError,
    },
    ws::{
        admission::CreateRoom,
        settings::{RoomSettings, RoomSettingsInput},
    },
};
use axum::http::StatusCode;
use zeroize::Zeroizing;

pub(super) fn password(value: Option<String>) -> Result<Option<Password>, ApiError> {
    value
        .map(|value| {
            let value = Zeroizing::new(value);
            Password::room(&value)
                .map_err(|_| ApiError(StatusCode::FORBIDDEN, ProtocolError::InvalidPassword {}))
        })
        .transpose()
}

pub(super) fn creation(request: RestRequest) -> Result<CreateRoom, ApiError> {
    let (settings, secret) = match request {
        RestRequest::CreateRoom {
            settings, password, ..
        } => (settings, password),
        other => {
            discard(other);
            return Err(ApiError::invalid());
        }
    };
    let password = password(secret)?;
    let custom = match settings.chip_mode {
        ChipMode::Numeric {} => {
            if settings.visuals_enabled {
                return Err(ApiError(
                    StatusCode::BAD_REQUEST,
                    ProtocolError::InvalidSettings {},
                ));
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
    };
    Ok(CreateRoom {
        settings: RoomSettings::parse(RoomSettingsInput {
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
        })
        .map_err(crate::ws::admission::AdmissionError::from)?,
        password,
    })
}

pub(super) fn discard(request: RestRequest) {
    match request {
        RestRequest::Register { password, .. } | RestRequest::Login { password, .. } => {
            drop(Zeroizing::new(password));
        }
        RestRequest::CreateRoom { password, .. }
        | RestRequest::JoinRoom { password, .. }
        | RestRequest::JoinByCode { password, .. } => drop(password.map(Zeroizing::new)),
        RestRequest::Guest { .. } | RestRequest::Logout { .. } => {}
    }
}
