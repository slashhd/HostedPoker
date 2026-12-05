use crate::{
    api::error::ApiError,
    auth::Password,
    protocol::{dto::rest::RestRequest, errors::ProtocolError},
    ws::{
        admission::CreateRoom,
        settings_input::{self, SettingsInputError},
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
    let (settings, secret, hidden) = match request {
        RestRequest::CreateRoom {
            settings,
            password,
            hidden,
            ..
        } => (settings, password, hidden.unwrap_or(false)),
        other => {
            discard(other);
            return Err(ApiError::invalid());
        }
    };
    let password = password(secret)?;
    Ok(CreateRoom {
        settings: settings_input::convert(settings).map_err(|error| match error {
            SettingsInputError::NumericVisuals => {
                ApiError(StatusCode::BAD_REQUEST, ProtocolError::InvalidSettings {})
            }
            SettingsInputError::Settings(error) => {
                crate::ws::admission::AdmissionError::from(error).into()
            }
        })?,
        password,
        hidden,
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
