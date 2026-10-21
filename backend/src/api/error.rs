use crate::{
    auth::AuthError,
    protocol::{
        dto::{counts::V1, rest::RestResponse},
        errors::ProtocolError,
    },
};
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

#[derive(Debug)]
pub struct ApiError(pub StatusCode, pub ProtocolError);
impl ApiError {
    pub const fn invalid() -> Self {
        Self(StatusCode::BAD_REQUEST, ProtocolError::InvalidMessage {})
    }
    pub const fn internal() -> Self {
        Self(StatusCode::SERVICE_UNAVAILABLE, ProtocolError::Internal {})
    }
    pub const fn unauthorized() -> Self {
        Self(StatusCode::UNAUTHORIZED, ProtocolError::Unauthorized {})
    }
    pub const fn security() -> Self {
        Self(StatusCode::FORBIDDEN, ProtocolError::CsrfRejected {})
    }
    pub const fn not_found() -> Self {
        Self(StatusCode::NOT_FOUND, ProtocolError::Forbidden {})
    }
    pub const fn method() -> Self {
        Self(
            StatusCode::METHOD_NOT_ALLOWED,
            ProtocolError::InvalidMessage {},
        )
    }
}
impl From<AuthError> for ApiError {
    fn from(error: AuthError) -> Self {
        match error {
            AuthError::Credentials | AuthError::Session => Self::unauthorized(),
            AuthError::Request => Self::security(),
            AuthError::Seated => Self(StatusCode::CONFLICT, ProtocolError::Forbidden {}),
            AuthError::Limited => {
                Self(StatusCode::TOO_MANY_REQUESTS, ProtocolError::RateLimited {})
            }
            AuthError::Unavailable
            | AuthError::MaintenanceUnavailable
            | AuthError::Configuration => Self::internal(),
        }
    }
}
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            self.0,
            Json(RestResponse::Error {
                protocol_version: V1,
                error: self.1,
            }),
        )
            .into_response()
    }
}
