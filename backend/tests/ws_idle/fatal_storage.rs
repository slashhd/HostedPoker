use super::{probe, rooms, support::Harness};
use openholdem_backend::auth::{AuthError, AuthMutation, Mutation, MutationProof};

#[tokio::test]
async fn metadata_integrity_failure_still_revokes_all_authority() -> rooms::TestResult {
    let mut harness = Harness::new().await?;
    let registered = harness
        .fixture
        .service
        .authenticate(harness.tokens[0].clone())
        .await?;
    let guest = harness
        .fixture
        .service
        .authenticate(harness.tokens[1].clone())
        .await?;
    sqlx::query("CREATE TRIGGER reject_idle_update BEFORE UPDATE OF last_seen_at ON sessions BEGIN SELECT RAISE(ABORT, 'invariant'); END")
        .execute(harness.fixture.database.pool()).await?;

    let denied = harness
        .fixture
        .service
        .authenticate(harness.tokens[0].clone())
        .await;
    let valid = (registered.is_valid(), guest.is_valid());
    let owner = probe::fence(&harness).await;
    harness.close().await?;
    drop(harness);

    assert!(matches!(denied, Err(AuthError::Unavailable)));
    assert_eq!(valid, (false, false));
    assert!(owner.is_err());
    eprintln!(
        "SQLITE_CONSTRAINT_TRIGGER metadata invariant: fatal Unavailable, all leases invalid, owner refuses further work"
    );
    Ok(())
}

#[tokio::test]
async fn credential_transaction_busy_remains_fatal_not_maintenance() -> rooms::TestResult {
    let mut harness = Harness::new().await?;
    let registered = harness
        .fixture
        .service
        .authenticate(harness.tokens[0].clone())
        .await?;
    let guest = harness
        .fixture
        .service
        .authenticate(harness.tokens[1].clone())
        .await?;
    let bootstrap = harness
        .fixture
        .service
        .session(None, rooms::address(503))
        .await?;
    let token = bootstrap.token;
    let request = AuthMutation {
        proof: MutationProof::new(
            token.clone(),
            [
                "https://poker.example",
                "application/json",
                token.csrf().expose(),
            ],
        )?,
        mutation: Mutation::Guest,
        address: rooms::address(503),
    };
    let lock = harness
        .fixture
        .database
        .pool()
        .begin_with("BEGIN IMMEDIATE")
        .await?;

    let denied = harness.fixture.service.mutate(request).await;
    let valid = (registered.is_valid(), guest.is_valid());
    lock.rollback().await?;
    let owner = probe::fence(&harness).await;
    harness.close().await?;
    drop(harness);

    assert!(matches!(denied, Err(AuthError::Unavailable)));
    assert_eq!(valid, (false, false));
    assert!(owner.is_err());
    eprintln!(
        "actual credential transaction SQLITE_BUSY: fatal Unavailable, no credentials granted, all leases invalid, owner stopped"
    );
    Ok(())
}
