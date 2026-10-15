//! Durable rotation recovery through the public auth service.
#[path = "support/auth.rs"]
mod support;

use openholdem_backend::{
    auth::{AuthError, AuthRuntime},
    db::Database,
};
use support::{Fixture, IP, TestResult, login, policy, register, request};

#[tokio::test]
async fn registered_rotation_survives_reopen_without_restoring_old_authority() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let bootstrap = fixture.service.session(None, IP).await?;
    let original = fixture
        .service
        .mutate(request(&bootstrap.token, register()?)?)
        .await?;
    let original_lease = fixture.service.authenticate(original.token.clone()).await?;
    fixture.clock.advance(60);

    let rotated = fixture
        .service
        .mutate(request(&original.token, login()?)?)
        .await?;

    assert_eq!(rotated.principal, original.principal);
    assert_ne!(rotated.token.expose(), original.token.expose());
    assert!(!original_lease.is_valid());
    fixture.close().await?;
    fixture.database = Database::open(&fixture.disk.path()).await?;
    (fixture.service, fixture.runtime) =
        AuthRuntime::start(&fixture.database, policy()?, fixture.clock.clone()).await?;
    assert!(matches!(
        fixture.service.authenticate(original.token).await,
        Err(AuthError::Session)
    ));
    assert_eq!(
        fixture
            .service
            .authenticate(rotated.token)
            .await?
            .principal(),
        rotated.principal.as_ref().ok_or(AuthError::Session)?
    );
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM sessions")
        .fetch_one(fixture.database.pool())
        .await?;
    assert_eq!(count, 1);
    fixture.close().await
}
