use super::{ApiState, error::ApiError, headers};
use crate::{
    protocol::dto::{counts::V1, rest::RestResponse},
    ws::admission::AdmissionError,
};
use axum::{
    Json,
    extract::{Request, State},
    http::StatusCode,
};

pub(super) async fn get(
    State(state): State<ApiState>,
    request: Request,
) -> Result<Json<RestResponse>, ApiError> {
    headers::read(&request)?;
    let token = headers::token(request.headers(), &state)?.ok_or_else(ApiError::unauthorized)?;
    let lease = state.auth.authenticate(token).await?;
    let snapshot = state
        .registry
        .lobby_snapshot(&lease)
        .await
        .map_err(|error| match error {
            AdmissionError::Auth(error) => ApiError::from(error),
            AdmissionError::Limited => ApiError(
                StatusCode::TOO_MANY_REQUESTS,
                crate::protocol::errors::ProtocolError::RateLimited {},
            ),
            AdmissionError::Settings(_)
            | AdmissionError::Chips(_)
            | AdmissionError::Money(_)
            | AdmissionError::Solver(_)
            | AdmissionError::Password
            | AdmissionError::Room
            | AdmissionError::Full
            | AdmissionError::RoomLimit
            | AdmissionError::Unavailable => ApiError::internal(),
        })?;
    Ok(Json(RestResponse::Rooms {
        protocol_version: V1,
        snapshot,
    }))
}
