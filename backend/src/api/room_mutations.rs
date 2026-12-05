//! Authenticated creation and admission on the startup-owned room runtime.

mod input;

use super::{ApiState, error::ApiError, headers, security_headers};
use crate::{
    protocol::dto::{
        counts::V1,
        rest::{RestRequest, RestResponse, parse_rest_request},
    },
    ws::{
        Admission,
        admission::{AdmissionContext, JoinRoom, JoinTarget},
        runtime::RoomService,
    },
};
use axum::{
    Json, Router,
    body::to_bytes,
    extract::{Path, Request, State, rejection::PathRejection},
    http::StatusCode,
    middleware,
    routing::post,
};
use zeroize::Zeroizing;

#[derive(Clone)]
struct Mutations {
    api: ApiState,
    rooms: RoomService,
}

/// Merge with `api::router` before serving with transport `ConnectInfo`.
///
/// Retain the corresponding `RoomRuntime` beside the authentication owner.
/// The shared `/rooms` method fallback belongs solely to the discovery router.
pub fn router(state: ApiState, rooms: RoomService) -> Router {
    Router::new()
        .route("/api/v1/rooms", post(create))
        .route("/api/v1/rooms/join-by-code", post(code).fallback(method))
        .route("/api/v1/rooms/{id}/join", post(id).fallback(method))
        .layer(middleware::from_fn(security_headers))
        .with_state(Mutations { api: state, rooms })
}

async fn method() -> ApiError {
    ApiError::method()
}

async fn body(
    state: &ApiState,
    request: Request,
) -> Result<(AdmissionContext, RestRequest), ApiError> {
    let proof = headers::proof(&request, state)?;
    let token = state.policy.checked_token(proof)?;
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
    let request =
        parse_rest_request(&text).map_err(|error| ApiError(StatusCode::BAD_REQUEST, error))?;
    Ok((AdmissionContext { token, address }, request))
}

async fn create(
    State(state): State<Mutations>,
    request: Request,
) -> Result<Json<RestResponse>, ApiError> {
    let (context, request) = body(&state.api, request).await?;
    let creation = input::creation(request)?;
    let created = state.rooms.create(context, creation).await?;
    Ok(joined(&created.admission))
}

async fn code(
    State(state): State<Mutations>,
    request: Request,
) -> Result<Json<RestResponse>, ApiError> {
    let (context, request) = body(&state.api, request).await?;
    let (target, password, buy_in) = match request {
        RestRequest::JoinByCode {
            code,
            password,
            buy_in,
            ..
        } => (JoinTarget::Code(code), password, buy_in),
        other => {
            input::discard(other);
            return Err(ApiError::invalid());
        }
    };
    let request = JoinRoom {
        target,
        password: input::password(password)?,
        buy_in: buy_in.map(|amount| amount.0),
    };
    Ok(joined(&state.rooms.join(context, request).await?))
}

async fn id(
    State(state): State<Mutations>,
    path: Result<Path<String>, PathRejection>,
    request: Request,
) -> Result<Json<RestResponse>, ApiError> {
    let Path(path) = path.map_err(|_| ApiError::invalid())?;
    let path =
        crate::protocol::dto::scalars::RoomId::try_from(path).map_err(|_| ApiError::invalid())?;
    let (context, request) = body(&state.api, request).await?;
    let (room_id, password, buy_in) = match request {
        RestRequest::JoinRoom {
            room_id,
            password,
            buy_in,
            ..
        } => (room_id, password, buy_in),
        other => {
            input::discard(other);
            return Err(ApiError::invalid());
        }
    };
    let password = input::password(password)?;
    if path != room_id {
        return Err(ApiError::invalid());
    }
    let request = JoinRoom {
        target: JoinTarget::Id(room_id.0),
        password,
        buy_in: Some(buy_in.0),
    };
    Ok(joined(&state.rooms.join(context, request).await?))
}

fn joined(admission: &Admission) -> Json<RestResponse> {
    let identity = admission.handle.identity();
    Json(RestResponse::JoinedRoom {
        protocol_version: V1,
        room_id: identity.room_id.into(),
        incarnation_id: identity.incarnation_id.into(),
    })
}
