//! Cookie-authenticated WebSocket upgrade using the application's shared services.

use super::{connection, registry::RoomRegistry, socket_budget::Budgets};
use crate::{
    api::{error::ApiError, headers},
    auth::{AuthService, RequestPolicy},
    protocol::errors::ProtocolError,
};
use axum::{
    Router,
    extract::{FromRequestParts, Request, State, WebSocketUpgrade},
    http::StatusCode,
    response::Response,
    routing::get,
};

/// Shared transport budgets and existing authority handles; clone once per router.
#[derive(Debug, Clone)]
pub struct WsState {
    pub(super) auth: AuthService,
    pub(super) registry: RoomRegistry,
    pub(super) rooms: Option<super::runtime::RoomService>,
    policy: RequestPolicy,
    budgets: Budgets,
    waiting_rooms_only: bool,
}

impl WsState {
    /// Raw/generic-actor transport without production settings preparation.
    /// `UpdateSettings` is unsupported; use `with_rooms` for production rooms.
    #[must_use]
    pub fn new(auth: AuthService, registry: RoomRegistry, policy: RequestPolicy) -> Self {
        Self {
            auth,
            registry,
            rooms: None,
            policy,
            budgets: Budgets::default(),
            waiting_rooms_only: false,
        }
    }

    /// Derives authentication and registry from the HTTP room service itself.
    #[must_use]
    pub fn with_rooms(rooms: super::runtime::RoomService, policy: RequestPolicy) -> Self {
        let registry = rooms.transport_registry();
        Self {
            auth: registry.auth.clone(),
            registry,
            rooms: Some(rooms),
            policy,
            budgets: Budgets::default(),
            waiting_rooms_only: false,
        }
    }

    /// Local waiting-table transport with settings mutations but without game controls.
    /// Starting hands requires a separate durable settlement integration.
    #[must_use]
    pub fn waiting_rooms(rooms: super::runtime::RoomService, policy: RequestPolicy) -> Self {
        Self {
            waiting_rooms_only: true,
            ..Self::with_rooms(rooms, policy)
        }
    }

    pub(super) const fn check_command(
        &self,
        message: &crate::protocol::dto::ClientMessage,
    ) -> Result<(), ProtocolError> {
        use crate::protocol::dto::ClientMessage;
        if !self.waiting_rooms_only {
            return Ok(());
        }
        match message {
            ClientMessage::Hello { .. }
            | ClientMessage::SubscribeLobby { .. }
            | ClientMessage::SubscribeRoom { .. }
            | ClientMessage::RequestSnapshot { .. }
            | ClientMessage::UpdateSettings { .. }
            | ClientMessage::LeaveRoom { .. } => Ok(()),
            ClientMessage::Start { .. }
            | ClientMessage::SkipResult { .. }
            | ClientMessage::Pause { .. }
            | ClientMessage::Resume { .. }
            | ClientMessage::Close { .. }
            | ClientMessage::PlayerAction { .. }
            | ClientMessage::SetSitOut { .. }
            | ClientMessage::Rebuy { .. } => Err(ProtocolError::IllegalAction {}),
        }
    }
}

/// Mounts `/ws`; merge with the existing identity router before serving.
pub fn router(state: WsState) -> Router {
    Router::new().route("/ws", get(upgrade)).with_state(state)
}

async fn upgrade(State(state): State<WsState>, request: Request) -> Result<Response, ApiError> {
    headers::read(&request)?;
    for name in [
        "sec-websocket-key",
        "sec-websocket-version",
        "sec-websocket-protocol",
        "sec-websocket-extensions",
    ] {
        headers::single(request.headers(), name)?;
    }
    let origin = headers::single(request.headers(), "origin")?.ok_or_else(ApiError::security)?;
    state.policy.check_origin(origin)?;
    if headers::single(request.headers(), "sec-websocket-protocol")? != Some("openholdem.v1") {
        return Err(ApiError(
            StatusCode::BAD_REQUEST,
            ProtocolError::ProtocolMismatch {
                supported_version: 1,
            },
        ));
    }
    let token = headers::policy_token(request.headers(), &state.policy)?
        .ok_or_else(ApiError::unauthorized)?;
    let session = state.auth.authenticate(token.clone()).await?;
    let reservation = state
        .budgets
        .reserve(session.principal().player_id())
        .map_err(|error| ApiError(StatusCode::TOO_MANY_REQUESTS, error))?;
    let (mut parts, _) = request.into_parts();
    let websocket = WebSocketUpgrade::from_request_parts(&mut parts, &())
        .await
        .map_err(|_| ApiError::invalid())?;
    Ok(websocket
        .protocols(["openholdem.v1"])
        .read_buffer_size(16_384)
        .max_frame_size(16_384)
        .max_message_size(16_384)
        .write_buffer_size(0)
        .max_write_buffer_size(131_072)
        .accept_unmasked_frames(false)
        .on_upgrade(move |socket| {
            connection::run(
                socket,
                connection::Accepted {
                    state,
                    session,
                    csrf: token.csrf(),
                    token,
                    reservation,
                },
            )
        }))
}
