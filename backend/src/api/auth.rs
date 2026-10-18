use super::{ApiState, error::ApiError, headers, session};
use crate::{
    auth::{AuthMutation, DisplayName, Mutation, Password, Username},
    protocol::dto::rest::{RestRequest, parse_rest_request},
};
use axum::{
    body::to_bytes,
    extract::{Path, Request, State, rejection::PathRejection},
    http::StatusCode,
    response::Response,
};
use zeroize::Zeroizing;

pub(super) async fn post(
    State(state): State<ApiState>,
    operation: Result<Path<String>, PathRejection>,
    request: Request,
) -> Result<Response, ApiError> {
    let Path(operation) = operation.map_err(|_| ApiError::invalid())?;
    let proof = headers::proof(&request, &state)?;
    let address = headers::peer(&request)?;
    let bytes = to_bytes(request.into_body(), 16 * 1024)
        .await
        .map_err(|_| {
            ApiError(
                StatusCode::PAYLOAD_TOO_LARGE,
                crate::protocol::errors::ProtocolError::InvalidMessage {},
            )
        })?;
    let text = Zeroizing::new(String::from_utf8(bytes.to_vec()).map_err(|_| ApiError::invalid())?);
    let body =
        parse_rest_request(&text).map_err(|error| ApiError(StatusCode::BAD_REQUEST, error))?;
    let mutation = match body {
        RestRequest::Register {
            username,
            display_name,
            password,
            ..
        } => {
            let password = Zeroizing::new(password);
            if operation != "register" {
                return Err(ApiError::invalid());
            }
            Mutation::Register {
                username: Username::parse(&username)?,
                display_name: DisplayName::parse(&display_name)?,
                password: Password::account(&password)?,
            }
        }
        RestRequest::Login {
            username, password, ..
        } => {
            let password = Zeroizing::new(password);
            if operation != "login" {
                return Err(ApiError::invalid());
            }
            Mutation::Login {
                username: Username::parse(&username)?,
                password: Password::account(&password)?,
            }
        }
        RestRequest::Guest { .. } => {
            if operation != "guest" {
                return Err(ApiError::invalid());
            }
            Mutation::Guest
        }
        RestRequest::Logout { .. } => {
            if operation != "logout" {
                return Err(ApiError::invalid());
            }
            Mutation::Logout
        }
        RestRequest::CreateRoom { .. }
        | RestRequest::JoinRoom { .. }
        | RestRequest::JoinByCode { .. } => return Err(ApiError::invalid()),
    };
    let current = state
        .auth
        .mutate(AuthMutation {
            proof,
            mutation,
            address,
        })
        .await?;
    session::response(&state, current)
}
