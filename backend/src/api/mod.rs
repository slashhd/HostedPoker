//! Thin HTTP identity adapters over the shared supervised authentication owner.
mod auth;
pub(crate) mod error;
pub(crate) mod headers;
mod session;
mod stats;

use crate::{
    auth::{AuthService, RequestPolicy},
    db::Database,
};
use axum::{
    Router,
    http::{HeaderValue, header},
    middleware,
    response::IntoResponse,
    routing::{get, post},
};
use error::ApiError;

/// Shared handles only. Startup must retain and drain the corresponding `AuthRuntime`.
#[derive(Debug, Clone)]
pub struct ApiState {
    auth: AuthService,
    database: Database,
    policy: RequestPolicy,
}
impl ApiState {
    /// Uses the same database and request policy as the supplied auth service.
    #[must_use]
    pub const fn new(auth: AuthService, database: Database, policy: RequestPolicy) -> Self {
        Self {
            auth,
            database,
            policy,
        }
    }
}

/// Builds the identity router. Serve with `into_make_service_with_connect_info::<SocketAddr>()`.
/// The caller must present `RequestPolicy::warning()` at startup in explicit HTTP mode.
pub fn router(state: ApiState) -> Router {
    Router::new()
        .route("/api/v1/session", get(session::get))
        .route("/api/v1/auth/{operation}", post(auth::post))
        .route("/api/v1/me/stats", get(stats::get))
        .fallback(|| async { ApiError::not_found().into_response() })
        .method_not_allowed_fallback(|| async { ApiError::method().into_response() })
        .layer(middleware::from_fn(
            |request, next: middleware::Next| async move {
                let mut response = next.run(request).await;
                response
                    .headers_mut()
                    .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
                response.headers_mut().insert(
                    "x-content-type-options",
                    HeaderValue::from_static("nosniff"),
                );
                response
            },
        ))
        .with_state(state)
}
