use super::{ApiState, error::ApiError, headers};
use crate::{
    auth::Principal,
    db::stats,
    engine::money::Counter,
    protocol::{
        dto::{
            counts::V1,
            rest::{LifetimeStats, RestResponse},
        },
        errors::ProtocolError,
    },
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
    let user = match lease.principal() {
        Principal::Guest { .. } => {
            return Err(ApiError(
                StatusCode::FORBIDDEN,
                ProtocolError::GuestStatsUnavailable {},
            ));
        }
        Principal::Registered { user_id, .. } => *user_id,
    };
    let totals = stats::read(&state.database, user)
        .await
        .map_err(|_| ApiError::internal())?
        .ok_or_else(ApiError::internal)?;
    if !lease.is_valid() {
        return Err(ApiError::unauthorized());
    }
    Ok(Json(RestResponse::Stats {
        protocol_version: V1,
        stats: LifetimeStats {
            hands_played: totals.hands_played.into(),
            hands_won: totals.hands_won.into(),
            showdowns_played: totals.showdowns_played.into(),
            showdowns_won: totals.showdowns_won.into(),
            chips_won: Counter::new(totals.chips_won.value()).into(),
            chips_lost: Counter::new(totals.chips_lost.value()).into(),
            biggest_win: Counter::new(totals.biggest_win.value()).into(),
            biggest_loss: Counter::new(totals.biggest_loss.value()).into(),
        },
    }))
}
