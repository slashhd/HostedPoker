use super::support::{Fixture, ORIGIN, TestResult, guest, login, register};
use axum::{body::Body, http::Request};
use openholdem_backend::auth::SessionToken;
use serde_json::json;
use std::sync::atomic::Ordering;

#[tokio::test]
async fn malformed_mismatched_and_oversized_bodies_never_rotate() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let bootstrap = fixture.get("/api/v1/session", None).await?;
    for (body, status, code) in [
        ("{".to_owned(), 400, "INVALID_MESSAGE"),
        (
            r#"{"type":"guest","protocolVersion":1,"userId":"forged"}"#.into(),
            400,
            "INVALID_MESSAGE",
        ),
        (
            r#"{"type":"guest","protocolVersion":2}"#.into(),
            400,
            "PROTOCOL_MISMATCH",
        ),
        (
            r#"{"type":"guest","protocolVersion":1,"protocolVersion":1}"#.into(),
            400,
            "INVALID_MESSAGE",
        ),
        (" ".repeat(16385), 413, "INVALID_MESSAGE"),
    ] {
        let result = fixture
            .send(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/auth/guest")
                    .header("cookie", &bootstrap.cookie)
                    .header("origin", ORIGIN)
                    .header("content-type", "application/json")
                    .header(
                        "x-csrf-token",
                        bootstrap.field("/csrfToken")?.as_str().ok_or("csrf")?,
                    )
                    .body(Body::from(body))?,
            )
            .await?;
        assert_eq!(result.status, status);
        assert_eq!(result.field("/error/type")?, code);
        assert_eq!(result.cookie, "");
    }
    assert_eq!(
        fixture.post("login", &bootstrap, guest()).await?.status,
        400
    );
    let boundary = format!("{}{}", serde_json::to_string(&guest())?, " ".repeat(16348));
    assert_eq!(boundary.len(), 16384);
    let accepted = fixture
        .send(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/guest")
                .header("cookie", &bootstrap.cookie)
                .header("origin", ORIGIN)
                .header("content-type", "application/json")
                .header(
                    "x-csrf-token",
                    bootstrap.field("/csrfToken")?.as_str().ok_or("csrf")?,
                )
                .body(Body::from(boundary))?,
        )
        .await?;
    assert_eq!(accepted.status, 200);
    fixture.close().await
}

#[tokio::test]
async fn duplicate_headers_foreign_origin_content_type_and_csrf_are_denied() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let bootstrap = fixture.get("/api/v1/session", None).await?;
    let csrf = bootstrap.field("/csrfToken")?.as_str().ok_or("csrf")?;
    for header in [
        "cookie",
        "origin",
        "content-type",
        "x-csrf-token",
        "authorization",
    ] {
        let mut request = Request::builder()
            .method("POST")
            .uri("/api/v1/auth/guest")
            .header("cookie", &bootstrap.cookie)
            .header("origin", ORIGIN)
            .header("content-type", "application/json")
            .header("x-csrf-token", csrf);
        request = request.header(header, "duplicate");
        if header == "authorization" {
            request = request.header(header, "duplicate");
        }
        let result = fixture
            .send(request.body(Body::from(guest().to_string()))?)
            .await?;
        assert_eq!(result.status, 400, "{header}");
    }
    for (origin, content, proof) in [
        ("https://evil.example", "application/json", csrf),
        ("null", "application/json", csrf),
        ("https://poker.example/", "application/json", csrf),
        (ORIGIN, "text/plain", csrf),
        (ORIGIN, "application/json; charset=latin1", csrf),
        (ORIGIN, "application/json", "forged"),
    ] {
        let result = fixture
            .send(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/auth/guest")
                    .header("cookie", &bootstrap.cookie)
                    .header("origin", origin)
                    .header("content-type", content)
                    .header("x-csrf-token", proof)
                    .body(Body::from(guest().to_string()))?,
            )
            .await?;
        assert_eq!(result.status, 403);
    }
    let repeated_cookie = format!("{}; {}", bootstrap.cookie, bootstrap.cookie);
    assert_eq!(
        fixture
            .send(
                Request::builder()
                    .uri("/api/v1/session")
                    .header("cookie", repeated_cookie)
                    .body(Body::empty())?
            )
            .await?
            .status,
        400
    );
    assert_eq!(
        fixture
            .get("/api/v1/session", Some(&bootstrap))
            .await?
            .cookie,
        bootstrap.cookie
    );
    fixture.close().await
}

#[tokio::test]
async fn seat_fence_revocation_and_stale_proofs_survive_http_adaptation() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let bootstrap = fixture.get("/api/v1/session", None).await?;
    let account = fixture.post("register", &bootstrap, register()).await?;
    let token = SessionToken::parse(account.token()?)?;
    let mut lease = fixture.service.authenticate(token.clone()).await?;
    let seat = fixture
        .service
        .reserve_seat(token, "00000000-0000-4000-8000-000000000001".parse()?)
        .await?;
    for (path, body) in [
        ("guest", guest()),
        ("login", login()),
        ("register", register()),
        ("logout", json!({"type":"logout","protocolVersion":1})),
    ] {
        let result = fixture.post(path, &account, body).await?;
        assert_eq!(result.status, 409);
        assert_eq!(result.cookie, "");
        assert!(lease.is_valid());
    }
    drop(seat);
    let logged_out = fixture
        .post(
            "logout",
            &account,
            json!({"type":"logout","protocolVersion":1}),
        )
        .await?;
    assert_eq!(logged_out.status, 200);
    tokio::time::timeout(std::time::Duration::from_secs(1), lease.revoked()).await?;
    assert!(!lease.is_valid());
    assert_eq!(fixture.post("guest", &account, guest()).await?.status, 401);
    let stale_csrf = fixture
        .send(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/guest")
                .header("cookie", &logged_out.cookie)
                .header("origin", ORIGIN)
                .header("content-type", "application/json")
                .header(
                    "x-csrf-token",
                    account.field("/csrfToken")?.as_str().ok_or("csrf")?,
                )
                .body(Body::from(guest().to_string()))?,
        )
        .await?;
    assert_eq!(stale_csrf.status, 403);
    fixture.clock.0.fetch_add(601, Ordering::SeqCst);
    assert_eq!(
        fixture.post("guest", &logged_out, guest()).await?.status,
        401
    );
    let fresh = fixture.get("/api/v1/session", Some(&logged_out)).await?;
    assert_eq!(fresh.status, 200);
    assert_ne!(fresh.cookie, logged_out.cookie);
    fixture.close().await
}

#[tokio::test]
async fn transport_peer_not_forwarding_headers_owns_source_budget() -> TestResult {
    let mut fixture = Fixture::new().await?;
    for index in 0..21 {
        let result = fixture
            .send(
                Request::builder()
                    .uri("/api/v1/session")
                    .header("x-forwarded-for", format!("192.0.2.{index}"))
                    .header("forwarded", format!("for=192.0.2.{index}"))
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(result.status, if index < 20 { 200 } else { 429 });
    }
    fixture.close().await
}
