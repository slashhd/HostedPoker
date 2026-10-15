//! Real SQLite session lifecycle and hostile request regression scenarios.
#[path = "support/auth.rs"]
mod support;
use openholdem_backend::{
    auth::{
        AuthError, AuthMutation, AuthRuntime, Mutation, MutationProof, Principal, SessionToken,
    },
    db::Database,
};
use support::{Fixture, IP, ORIGIN, TestResult, login, policy, register, request};

#[tokio::test]
async fn registered_guest_and_bootstrap_sessions_rotate_and_expire() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let bootstrap = fixture.service.session(None, IP).await?;
    assert!(bootstrap.principal.is_none());
    fixture.clock.advance(600);
    assert!(matches!(
        fixture
            .service
            .mutate(request(&bootstrap.token, Mutation::Guest)?)
            .await,
        Err(AuthError::Session)
    ));
    let bootstrap = fixture.service.session(None, IP).await?;
    let guest = fixture
        .service
        .mutate(request(&bootstrap.token, Mutation::Guest)?)
        .await?;
    assert!(
        matches!(&guest.principal, Some(Principal::Guest { display_name, .. }) if display_name.starts_with("Guest-") && display_name.len() <= 32)
    );
    let guest_lease = fixture.service.authenticate(guest.token.clone()).await?;
    let account = fixture
        .service
        .mutate(request(&guest.token, register()?)?)
        .await?;
    assert!(!guest_lease.is_valid());
    let identity = account.principal.clone();
    let stored: Vec<Vec<u8>> = sqlx::query_scalar("SELECT token_hash FROM sessions")
        .fetch_all(fixture.database.pool())
        .await?;
    assert_eq!(stored.len(), 1);
    assert!(
        stored
            .iter()
            .all(|hash| hash.len() == 32 && hash.as_slice() != account.token.expose().as_bytes())
    );
    fixture.close().await?;
    fixture.database = Database::open(&fixture.disk.path()).await?;
    (fixture.service, fixture.runtime) =
        AuthRuntime::start(&fixture.database, policy()?, fixture.clock.clone()).await?;
    let restored = fixture
        .service
        .session(Some(account.token.clone()), IP)
        .await?;
    assert_eq!(restored.principal, identity);
    let lease = fixture.service.authenticate(restored.token.clone()).await?;
    let logged_out = fixture
        .service
        .mutate(request(&restored.token, Mutation::Logout)?)
        .await?;
    assert!(!lease.is_valid());
    assert!(fixture.service.authenticate(restored.token).await.is_err());
    let logged_in = fixture
        .service
        .mutate(request(&logged_out.token, login()?)?)
        .await?;
    assert_eq!(logged_in.principal, identity);
    fixture.clock.advance(43_200);
    assert!(fixture.service.authenticate(logged_in.token).await.is_err());
    let bootstrap = fixture.service.session(None, IP).await?;
    let guest = fixture
        .service
        .mutate(request(&bootstrap.token, Mutation::Guest)?)
        .await?;
    let lease = fixture.service.authenticate(guest.token.clone()).await?;
    fixture.clock.advance(86_400);
    assert!(!lease.is_valid());
    assert!(fixture.service.authenticate(guest.token).await.is_err());
    let users: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(fixture.database.pool())
        .await?;
    assert_eq!(users, 1);
    fixture.close().await
}

#[tokio::test]
async fn spoofed_ids_csrf_origins_and_old_tokens_are_rejected() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let bootstrap = fixture.service.session(None, IP).await?;
    for headers in [
        [
            "https://evil.example",
            "application/json",
            bootstrap.token.csrf().expose(),
        ],
        [ORIGIN, "text/plain", bootstrap.token.csrf().expose()],
        [ORIGIN, "application/json", "forged"],
    ] {
        let rejected = fixture
            .service
            .mutate(AuthMutation {
                proof: MutationProof::new(bootstrap.token.clone(), headers)?,
                mutation: Mutation::Guest,
                address: IP,
            })
            .await;
        assert!(matches!(rejected, Err(AuthError::Request)));
    }
    let guest = fixture
        .service
        .mutate(request(&bootstrap.token, Mutation::Guest)?)
        .await?;
    let principal = guest.principal.as_ref().ok_or(AuthError::Session)?;
    assert!(SessionToken::parse(&principal.player_id().to_string()).is_err());
    let forged = SessionToken::parse(&"0".repeat(64))?;
    assert!(fixture.service.authenticate(forged).await.is_err());
    assert!(
        fixture
            .service
            .mutate(request(&bootstrap.token, Mutation::Guest)?)
            .await
            .is_err()
    );
    let account = fixture
        .service
        .mutate(request(&guest.token, register()?)?)
        .await?;
    assert!(fixture.service.authenticate(guest.token).await.is_err());
    let logged_out = fixture
        .service
        .mutate(request(&account.token, Mutation::Logout)?)
        .await?;
    assert!(fixture.service.authenticate(account.token).await.is_err());
    let logged_in = fixture
        .service
        .mutate(request(&logged_out.token, login()?)?)
        .await?;
    assert!(
        fixture
            .service
            .authenticate(logged_in.token)
            .await?
            .is_valid()
    );
    fixture.close().await
}

#[tokio::test]
async fn absolute_expiry_survives_frequent_refreshes() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let bootstrap = fixture.service.session(None, IP).await?;
    let account = fixture
        .service
        .mutate(request(&bootstrap.token, register()?)?)
        .await?;
    for _ in 0..15 {
        fixture.clock.advance(39_600);
        assert!(
            fixture
                .service
                .authenticate(account.token.clone())
                .await?
                .is_valid()
        );
    }
    fixture.clock.advance(10_800);
    assert!(fixture.service.authenticate(account.token).await.is_err());
    fixture.close().await
}

#[tokio::test]
async fn seated_account_cannot_be_replaced_or_logged_into_from_another_session() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let bootstrap = fixture.service.session(None, IP).await?;
    let account = fixture
        .service
        .mutate(request(&bootstrap.token, register()?)?)
        .await?;
    let room = "00000000-0000-4000-8000-000000000001".parse()?;
    let seat = fixture
        .service
        .reserve_seat(account.token.clone(), room)
        .await?;
    let other = fixture.service.session(None, IP).await?;
    assert!(matches!(
        fixture
            .service
            .mutate(request(&other.token, login()?)?)
            .await,
        Err(AuthError::Seated)
    ));
    assert!(matches!(
        fixture
            .service
            .mutate(request(&account.token, Mutation::Logout)?)
            .await,
        Err(AuthError::Seated)
    ));
    drop(seat);
    assert!(
        fixture
            .service
            .mutate(request(&account.token, Mutation::Logout)?)
            .await?
            .principal
            .is_none()
    );
    fixture.close().await
}

#[tokio::test]
async fn storage_failure_closes_all_live_authority() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let bootstrap = fixture.service.session(None, IP).await?;
    let account = fixture
        .service
        .mutate(request(&bootstrap.token, register()?)?)
        .await?;
    let lease = fixture.service.authenticate(account.token.clone()).await?;
    fixture.database.pool().close().await;
    assert!(matches!(
        fixture
            .service
            .mutate(request(&account.token, Mutation::Logout)?)
            .await,
        Err(AuthError::Unavailable)
    ));
    assert!(!lease.is_valid());
    assert!(matches!(
        fixture.service.session(None, IP).await,
        Err(AuthError::Unavailable)
    ));
    fixture.close().await
}
