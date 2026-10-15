//! Bounded service admission against real SQLite and an injected clock.
#[path = "support/auth.rs"]
mod support;

use openholdem_backend::auth::{AuthError, Mutation, Password, Username};
use std::net::{IpAddr, Ipv4Addr};
use support::{Fixture, IP, TestResult, register, request};

#[tokio::test]
async fn ephemeral_capacity_is_reclaimed_only_after_expiry() -> TestResult {
    let mut fixture = Fixture::new().await?;
    for suffix in 0_u16..4096 {
        let [high, low] = suffix.to_be_bytes();
        fixture
            .service
            .session(None, IpAddr::V4(Ipv4Addr::new(10, 0, high, low)))
            .await?;
    }
    assert!(matches!(
        fixture.service.session(None, IP).await,
        Err(AuthError::Limited)
    ));
    fixture.clock.advance(600);
    assert!(fixture.service.session(None, IP).await?.principal.is_none());
    fixture.close().await?;
    let reopened = openholdem_backend::db::Database::open(&fixture.disk.path()).await?;
    let identities: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(reopened.pool())
        .await?;
    assert_eq!(identities, 0);
    reopened.pool().close().await;
    drop(fixture);
    Ok(())
}

#[tokio::test]
async fn source_burst_is_bounded_and_refills() -> TestResult {
    let mut fixture = Fixture::new().await?;
    for _ in 0..20 {
        fixture.service.session(None, IP).await?;
    }
    assert!(matches!(
        fixture.service.session(None, IP).await,
        Err(AuthError::Limited)
    ));
    fixture.clock.advance(1);
    assert!(fixture.service.session(None, IP).await.is_ok());
    fixture.close().await
}

#[tokio::test]
async fn account_failures_are_limited_across_fresh_bootstrap_sessions() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let bootstrap = fixture.service.session(None, IP).await?;
    let account = fixture
        .service
        .mutate(request(&bootstrap.token, register()?)?)
        .await?;
    fixture
        .service
        .mutate(request(&account.token, Mutation::Logout)?)
        .await?;
    for suffix in 0..10 {
        let address = IpAddr::V4(Ipv4Addr::new(10, 1, 0, suffix));
        let bootstrap = fixture.service.session(None, address).await?;
        let mut attempt = request(
            &bootstrap.token,
            Mutation::Login {
                username: Username::parse("ALICE_01")?,
                password: Password::account("incorrect password")?,
            },
        )?;
        attempt.address = address;
        assert!(matches!(
            fixture.service.mutate(attempt).await,
            Err(AuthError::Credentials)
        ));
    }
    let bootstrap = fixture.service.session(None, IP).await?;
    assert!(matches!(
        fixture
            .service
            .mutate(request(&bootstrap.token, support::login()?)?)
            .await,
        Err(AuthError::Limited)
    ));
    fixture.clock.advance(60);
    assert!(
        fixture
            .service
            .mutate(request(&bootstrap.token, support::login()?)?)
            .await
            .is_ok()
    );
    fixture.close().await
}

#[tokio::test]
async fn source_minute_budget_applies_even_with_refilled_burst() -> TestResult {
    let mut fixture = Fixture::new().await?;
    for index in 0..60 {
        if index > 0 {
            fixture.clock.advance(1);
        }
        fixture.service.session(None, IP).await?;
    }
    assert!(matches!(
        fixture.service.session(None, IP).await,
        Err(AuthError::Limited)
    ));
    fixture.clock.advance(1);
    assert!(fixture.service.session(None, IP).await.is_ok());
    fixture.close().await
}

#[tokio::test]
async fn session_failures_are_limited_across_source_addresses() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let bootstrap = fixture.service.session(None, IP).await?;
    for suffix in 0..10 {
        let mut attempt = request(&bootstrap.token, Mutation::Guest)?;
        attempt.proof = openholdem_backend::auth::MutationProof::new(
            bootstrap.token.clone(),
            [support::ORIGIN, "application/json", "forged"],
        )?;
        attempt.address = IpAddr::V4(Ipv4Addr::new(10, 2, 0, suffix));
        assert!(matches!(
            fixture.service.mutate(attempt).await,
            Err(AuthError::Request)
        ));
    }
    assert!(matches!(
        fixture
            .service
            .mutate(request(&bootstrap.token, Mutation::Guest)?)
            .await,
        Err(AuthError::Limited)
    ));
    fixture.clock.advance(60);
    assert!(
        fixture
            .service
            .mutate(request(&bootstrap.token, Mutation::Guest)?)
            .await
            .is_ok()
    );
    fixture.close().await
}
