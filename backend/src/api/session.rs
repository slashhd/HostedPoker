use super::{ApiState, error::ApiError, headers};
use crate::{
    auth::{Principal, Session},
    protocol::dto::{
        counts::V1,
        rest::{RestResponse, SessionIdentity},
    },
};
use axum::{
    Json,
    extract::{Request, State},
    http::{HeaderValue, header},
    response::{IntoResponse, Response},
};

pub(super) async fn get(
    State(state): State<ApiState>,
    request: Request,
) -> Result<Response, ApiError> {
    headers::read(&request)?;
    let token = headers::token(request.headers(), &state)?;
    let session = state.auth.session(token, headers::peer(&request)?).await?;
    response(&state, session)
}

pub(super) fn response(state: &ApiState, session: Session) -> Result<Response, ApiError> {
    let identity = match session.principal {
        None => SessionIdentity::Bootstrap {},
        Some(Principal::Guest {
            player_id,
            display_name,
        }) => SessionIdentity::Guest {
            player_id: player_id.into(),
            display_name,
        },
        Some(Principal::Registered {
            player_id,
            user_id,
            display_name,
        }) => SessionIdentity::Registered {
            player_id: player_id.into(),
            user_id: user_id.into(),
            display_name,
        },
    };
    let mut response = Json(RestResponse::Session {
        protocol_version: V1,
        identity,
        csrf_token: session.token.csrf().expose().to_owned(),
    })
    .into_response();
    let mut cookie = HeaderValue::from_str(&state.policy.cookie(&session.token))
        .map_err(|_| ApiError::internal())?;
    cookie.set_sensitive(true);
    response.headers_mut().insert(header::SET_COOKIE, cookie);
    Ok(response)
}
