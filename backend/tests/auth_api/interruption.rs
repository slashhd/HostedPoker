use super::support::{Fixture, ORIGIN, TestResult, guest};
use axum::{body::Body, extract::ConnectInfo, http::Request};
use std::{future::Future, net::SocketAddr, task::Poll};
use tower::ServiceExt;

#[tokio::test]
async fn repeated_dropped_http_replies_finish_rotation_and_recover_bootstrap() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let mut current = fixture.get("/api/v1/session", None).await?;
    for _ in 0..3 {
        let mut request = Request::builder()
            .method("POST")
            .uri("/api/v1/auth/guest")
            .header("cookie", &current.cookie)
            .header("origin", ORIGIN)
            .header("content-type", "application/json")
            .header(
                "x-csrf-token",
                current.field("/csrfToken")?.as_str().ok_or("csrf")?,
            )
            .body(Body::from(guest().to_string()))?;
        request
            .extensions_mut()
            .insert(ConnectInfo("127.0.0.1:50000".parse::<SocketAddr>()?));
        let mut response = Box::pin(fixture.app.clone().oneshot(request));

        std::future::poll_fn(|context| {
            assert!(response.as_mut().poll(context).is_pending());
            Poll::Ready(())
        })
        .await;
        drop(response);

        assert_eq!(fixture.post("guest", &current, guest()).await?.status, 401);
        let recovered = fixture.get("/api/v1/session", Some(&current)).await?;
        assert_eq!(recovered.field("/identity/type")?, "bootstrap");
        assert_ne!(recovered.cookie, current.cookie);
        current = recovered;
    }
    assert_eq!(fixture.post("guest", &current, guest()).await?.status, 200);
    let users: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(fixture.database.pool())
        .await?;
    assert_eq!(users, 0);
    fixture.close().await
}
