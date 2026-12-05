//! HTTP identity flows over the real shared auth service and SQLite repository.
#[path = "auth_api/interruption.rs"]
mod interruption;
#[path = "auth_api/security.rs"]
mod security;
#[path = "auth_api/stats.rs"]
mod stats;
#[path = "support/auth_api.rs"]
mod support;

use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use openholdem_backend::auth::SessionToken;
use openholdem_backend::protocol::{
    dto::{counts::V1, rest::RestResponse},
    errors::ProtocolError,
};
use serde_json::json;
use support::{Fixture, TestResult, guest, login, register};
use tower::ServiceExt;

#[tokio::test]
async fn malformed_utf8_operation_returns_typed_json_error() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let bootstrap = fixture.get("/api/v1/session", None).await?;
    let mut request = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/%FF")
        .header("cookie", &bootstrap.cookie)
        .header("origin", support::ORIGIN)
        .header("content-type", "application/json")
        .header(
            "x-csrf-token",
            bootstrap.field("/csrfToken")?.as_str().ok_or("csrf")?,
        )
        .body(Body::from(serde_json::to_vec(&guest())?))?;
    request.extensions_mut().insert(axum::extract::ConnectInfo(
        "127.0.0.1:50000".parse::<std::net::SocketAddr>()?,
    ));

    let response = fixture.app.clone().oneshot(request).await?;
    fixture.close().await?;
    drop(fixture);

    assert_eq!(response.status(), 400);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .ok_or("content-type")?,
        "application/json"
    );
    let body: RestResponse = serde_json::from_slice(&to_bytes(response.into_body(), 65536).await?)?;
    assert_eq!(
        serde_json::to_value(body)?,
        serde_json::to_value(RestResponse::Error {
            protocol_version: V1,
            error: ProtocolError::InvalidMessage {},
        })?
    );
    Ok(())
}

#[tokio::test]
async fn unknown_operation_returns_typed_json_error() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let bootstrap = fixture.get("/api/v1/session", None).await?;

    let response = fixture.post("unknown", &bootstrap, guest()).await?;

    assert_eq!(response.status, 400);
    assert_eq!(
        response.body,
        json!({"type":"error","protocolVersion":1,"error":{"type":"INVALID_MESSAGE"}})
    );
    fixture.close().await
}

#[tokio::test]
async fn register_login_guest_and_own_stats_flow() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let bootstrap = fixture.get("/api/v1/session", None).await?;
    assert_eq!(bootstrap.status, 200);
    assert_eq!(bootstrap.field("/identity/type")?, "bootstrap");
    let account = fixture.post("register", &bootstrap, register()).await?;
    assert_eq!(account.status, 200);
    assert_eq!(account.field("/identity/type")?, "registered");
    assert_ne!(account.cookie, bootstrap.cookie);
    let stats = fixture.get("/api/v1/me/stats", Some(&account)).await?;
    assert_eq!(stats.field("/stats/handsPlayed")?, "0");
    assert_eq!(stats.field("/stats/biggestWin")?, "0");
    assert_eq!(stats.field("/stats/biggestLoss")?, "0");
    let user = account.field("/identity/userId")?.as_str().ok_or("user")?;
    sqlx::query("UPDATE user_stats SET hands_played = 9007199254740993, chips_won = 9223372036854775807 WHERE user_id = ?")
        .bind(user).execute(fixture.database.pool()).await?;
    let exact = fixture.get("/api/v1/me/stats", Some(&account)).await?;
    assert_eq!(exact.field("/stats/handsPlayed")?, "9007199254740993");
    assert_eq!(exact.field("/stats/chipsWon")?, "9223372036854775807");
    let token = SessionToken::parse(account.token()?)?;
    let lease = fixture.service.authenticate(token).await?;
    let logged_out = fixture
        .post(
            "logout",
            &account,
            json!({"type":"logout","protocolVersion":1}),
        )
        .await?;
    assert_eq!(logged_out.status, 200);
    assert!(!lease.is_valid());
    assert_eq!(
        fixture
            .get("/api/v1/me/stats", Some(&account))
            .await?
            .status,
        401
    );
    let restored = fixture.post("login", &logged_out, login()).await?;
    assert_eq!(restored.status, 200);
    assert_eq!(restored.field("/identity")?, account.field("/identity")?);
    let ephemeral = fixture.post("guest", &restored, guest()).await?;
    assert_eq!(ephemeral.field("/identity/type")?, "guest");
    assert!(
        ephemeral
            .field("/identity/displayName")?
            .as_str()
            .ok_or("name")?
            .starts_with("Guest-")
    );
    assert_eq!(
        fixture
            .get("/api/v1/session", Some(&ephemeral))
            .await?
            .field("/identity")?,
        ephemeral.field("/identity")?
    );
    fixture.close().await
}

#[tokio::test]
async fn bad_credentials_foreign_stats_and_guest_persistence_are_denied() -> TestResult {
    let mut fixture = Fixture::new().await?;
    assert_eq!(fixture.get("/api/v1/me/stats", None).await?.status, 401);
    let bootstrap = fixture.get("/api/v1/session", None).await?;
    assert_eq!(
        fixture
            .get("/api/v1/me/stats", Some(&bootstrap))
            .await?
            .status,
        401
    );
    let account = fixture.post("register", &bootstrap, register()).await?;
    let other = fixture.get("/api/v1/session", None).await?;
    let duplicate = fixture.post("register", &other, register()).await?;
    let wrong = fixture.post("login", &other, json!({"type":"login","protocolVersion":1,"username":"alice_01","password":"wrong password value"})).await?;
    let missing = fixture.post("login", &other, json!({"type":"login","protocolVersion":1,"username":"missing_user","password":"wrong password value"})).await?;
    assert_eq!(
        (duplicate.status, wrong.status, missing.status),
        (401, 401, 401)
    );
    assert_eq!(duplicate.body, wrong.body);
    assert_eq!(wrong.body, missing.body);
    let user = account.field("/identity/userId")?.as_str().ok_or("user")?;
    assert_eq!(
        fixture
            .get(&format!("/api/v1/users/{user}/stats"), Some(&other))
            .await?
            .status,
        404
    );
    assert_eq!(
        fixture
            .get(&format!("/api/v1/me/stats?userId={user}"), Some(&account))
            .await?
            .status,
        400
    );
    let ephemeral = fixture.post("guest", &other, guest()).await?;
    let stats = fixture.get("/api/v1/me/stats", Some(&ephemeral)).await?;
    assert_eq!(stats.status, 403);
    assert_eq!(
        stats.body,
        json!({"type":"error","protocolVersion":1,"error":{"type":"GUEST_STATS_UNAVAILABLE"}})
    );
    let counts: (i64,i64,i64) = sqlx::query_as("SELECT (SELECT count(*) FROM users), (SELECT count(*) FROM user_stats), (SELECT count(*) FROM hand_results)")
        .fetch_one(fixture.database.pool()).await?;
    assert_eq!(counts, (1, 1, 0));
    fixture.close().await
}
