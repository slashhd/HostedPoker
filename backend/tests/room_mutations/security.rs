use super::{
    http::{Http, Result},
    mutations::{creation, join},
    rooms,
};
use openholdem_backend::{
    auth::{AuthError, Clock, Timestamp},
    protocol::dto::rest::RestResponse,
};
use serde_json::json;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

#[tokio::test]
async fn mutations_reject_malformed_variant_path_and_bounded_body_inputs() -> Result<()> {
    // Given a live principal without a seat.
    let mut http = Http::new().await?;
    let guest = http.fixture.guest().await?;
    let mut unknown = creation("Unknown");
    unknown
        .get_mut("settings")
        .and_then(serde_json::Value::as_object_mut)
        .ok_or("settings")?
        .insert("awards".to_owned(), json!(100));
    let room_id = "00000000-0000-0000-0000-000000000001";
    // When endpoint, path, version, fields or body limit violate the strict contract.
    for (path, body, status) in [
        ("/api/v1/rooms".to_owned(), "{".to_owned(), 400),
        ("/api/v1/rooms".to_owned(), unknown.to_string(), 400),
        ("/api/v1/rooms".to_owned(), " ".repeat(16385), 413),
        (
            "/api/v1/rooms".to_owned(),
            json!({"type":"guest","protocolVersion":1}).to_string(),
            400,
        ),
        (
            "/api/v1/rooms".to_owned(),
            json!({"type":"guest","protocolVersion":2}).to_string(),
            400,
        ),
        (
            "/api/v1/rooms?x=1".to_owned(),
            creation("Query").to_string(),
            400,
        ),
        (
            "/api/v1/rooms/join-by-code".to_owned(),
            creation("Wrong variant").to_string(),
            400,
        ),
        (
            format!("/api/v1/rooms/{room_id}/join"),
            join("00000000-0000-0000-0000-000000000002", false).to_string(),
            400,
        ),
        (
            "/api/v1/rooms/%FF/join".to_owned(),
            join(room_id, false).to_string(),
            400,
        ),
        (
            "/api/v1/rooms/not-a-uuid/join".to_owned(),
            join(room_id, false).to_string(),
            400,
        ),
    ] {
        let reply = http.post(&guest, (&path, &body)).await?;
        // Then every failure is typed JSON without submitted settings or credentials.
        assert_eq!(reply.status, status, "{path}: {}", reply.raw);
        assert!(matches!(reply.body, RestResponse::Error { .. }));
    }
    assert_eq!(
        http.get(Some(&guest), "/api/v1/rooms")
            .await?
            .snapshot()?
            .rooms
            .len(),
        0
    );
    http.close().await
}

#[tokio::test]
async fn mutations_enforce_constant_time_csrf_origin_and_unambiguous_headers() -> Result<()> {
    // Given a valid cookie with independently corrupted browser security inputs.
    let mut http = Http::new().await?;
    let guest = http.fixture.guest().await?;
    let body = creation("Security").to_string();
    for (origin, content, csrf, extra, status) in [
        (
            "https://evil.example",
            "application/json",
            guest.csrf().expose().to_owned(),
            String::new(),
            403,
        ),
        (
            "https://poker.example",
            "text/plain",
            guest.csrf().expose().to_owned(),
            String::new(),
            403,
        ),
        (
            "https://poker.example",
            "application/json",
            "forged".to_owned(),
            String::new(),
            403,
        ),
        (
            "https://poker.example",
            "application/json",
            guest.csrf().expose().to_owned(),
            "Origin: https://poker.example\r\n".to_owned(),
            400,
        ),
        (
            "https://poker.example",
            "application/json",
            guest.csrf().expose().to_owned(),
            format!("Cookie: __Host-openholdem={}\r\n", guest.expose()),
            400,
        ),
        (
            "https://poker.example",
            "application/json",
            guest.csrf().expose().to_owned(),
            "X-CSRF-Token: duplicate\r\n".to_owned(),
            400,
        ),
    ] {
        for path in [
            "/api/v1/rooms",
            "/api/v1/rooms/join-by-code",
            "/api/v1/rooms/00000000-0000-0000-0000-000000000001/join",
        ] {
            // When a real TCP request reaches the mutation adapter.
            let reply = http.request(&format!("POST {path} HTTP/1.1\r\nHost: localhost\r\nCookie: __Host-openholdem={}\r\nOrigin: {origin}\r\nContent-Type: {content}\r\nX-CSRF-Token: {csrf}\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{body}", guest.expose(), body.len())).await?;
            // Then no forged proof is mistaken for checked CSRF authority.
            assert_eq!(reply.status, status);
            assert!(!reply.raw.contains(guest.expose()));
        }
    }
    assert_eq!(
        http.get(Some(&guest), "/api/v1/rooms")
            .await?
            .snapshot()?
            .rooms
            .len(),
        0
    );
    http.close().await
}

#[derive(Debug)]
struct TestClock(AtomicU64);
impl Clock for TestClock {
    fn now(&self) -> std::result::Result<Timestamp, AuthError> {
        Timestamp::new(self.0.load(Ordering::SeqCst))
    }
}

#[tokio::test]
async fn anonymous_bootstrap_revoked_and_expired_principals_cannot_create() -> Result<()> {
    // Given a controllable real auth owner and expired or unauthenticated credentials.
    let clock = Arc::new(TestClock(AtomicU64::new(1_000_000)));
    let fixture = rooms::Fixture::with_clock(clock.clone()).await?;
    let mut http = Http::with_fixture(fixture).await?;
    let bootstrap = http
        .fixture
        .service
        .session(None, rooms::address(0))
        .await?;
    let expired = http.fixture.guest().await?;
    let revoked = http.fixture.guest().await?;
    http.fixture
        .service
        .mutate(rooms::logout(&revoked)?)
        .await?;
    clock.0.store(1_000_000 + 86_400 * 8, Ordering::SeqCst);
    let body = creation("Denied").to_string();
    // When the actual room route receives each credential.
    for token in [&bootstrap.token, &expired, &revoked] {
        let reply = http.post(token, ("/api/v1/rooms", &body)).await?;
        // Then the runtime authenticates the token rather than trusting its CSRF proof.
        assert_eq!(reply.status, 401);
    }
    let anonymous = http.request(&format!("POST /api/v1/rooms HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())).await?;
    assert_eq!(anonymous.status, 401);
    http.close().await
}

#[tokio::test]
async fn merged_common_uri_and_join_methods_have_typed_noncacheable_fallbacks() -> Result<()> {
    // Given merged GET and POST /rooms routers with only one shared method fallback.
    let mut http = Http::new().await?;
    // When unsupported methods and unknown routes hit the composed real server.
    for (method, path, status) in [
        ("PUT", "/api/v1/rooms", 405),
        ("GET", "/api/v1/rooms/join-by-code", 405),
        ("GET", "/api/v1/rooms/%FF/join", 405),
        ("POST", "/api/v1/unknown", 404),
    ] {
        let reply = http.request(&format!("{method} {path} HTTP/1.1\r\nHost: localhost\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")).await?;
        // Then no Axum text rejection or method-router merge panic escapes.
        assert_eq!(reply.status, status);
        assert!(matches!(reply.body, RestResponse::Error { .. }));
    }
    http.close().await
}
