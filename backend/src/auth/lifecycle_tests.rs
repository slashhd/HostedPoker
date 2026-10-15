use super::Command;
use crate::{
    auth::{
        AuthError, AuthMutation, AuthRuntime, DisplayName, Mutation, MutationProof, Password,
        RequestPolicy, SystemClock, TransportSecurity, Username,
    },
    db::Database,
    engine::ids::RoomId,
};
use std::{
    net::{IpAddr, Ipv4Addr},
    sync::Arc,
    time::Duration,
};
use tokio::sync::oneshot;

use crate::auth::test_database as database;

type TestResult = Result<(), Box<dyn std::error::Error>>;
const ORIGIN: &str = "https://poker.example";
const IP: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

fn request(
    token: &crate::auth::SessionToken,
    mutation: Mutation,
) -> Result<AuthMutation, AuthError> {
    Ok(AuthMutation {
        proof: MutationProof::new(
            token.clone(),
            [ORIGIN, "application/json", token.csrf().expose()],
        )?,
        mutation,
        address: IP,
    })
}

#[tokio::test]
async fn cancellation_after_commit_keeps_fence_until_revocation() -> TestResult {
    let disk = database::TemporaryDatabase::new()?;
    let database = Database::open(&disk.path()).await?;
    let policy = RequestPolicy::new(ORIGIN, TransportSecurity::Https)?;
    let (service, mut runtime) =
        AuthRuntime::start(&database, policy, Arc::new(SystemClock)).await?;
    let bootstrap = service.session(None, IP).await?;
    let guest = service
        .mutate(request(&bootstrap.token, Mutation::Guest)?)
        .await?;
    let mut lease = service.authenticate(guest.token.clone()).await?;
    let (reached, committed) = oneshot::channel();
    let (release, resume) = oneshot::channel();
    service.submit(Command::AfterCommit(crate::auth::sessions::CommitBarrier {
        reached,
        release: resume,
    }))?;
    let registration = request(
        &guest.token,
        Mutation::Register {
            username: Username::parse("cancelled")?,
            display_name: DisplayName::parse("Cancelled")?,
            password: Password::account("correct horse battery")?,
        },
    )?;
    let client = service.clone();
    let requester = tokio::spawn(async move { client.mutate(registration).await });
    tokio::time::timeout(Duration::from_secs(10), committed).await??;
    let sessions: i64 = sqlx::query_scalar("SELECT count(*) FROM sessions")
        .fetch_one(database.pool())
        .await?;
    assert_eq!(sessions, 1);
    requester.abort();
    assert!(requester.await.is_err_and(|error| error.is_cancelled()));
    assert!(lease.is_valid());
    let (reply, mut reservation) = oneshot::channel();
    let room: RoomId = "00000000-0000-4000-8000-000000000001".parse()?;
    service.submit(Command::Reserve(guest.token.clone(), room, reply))?;
    assert!(matches!(
        reservation.try_recv(),
        Err(oneshot::error::TryRecvError::Empty)
    ));
    for _ in 0..126 {
        let (reply, receiver) = oneshot::channel();
        service.submit(Command::Authenticate(guest.token.clone(), reply))?;
        drop(receiver);
    }
    let (reply, receiver) = oneshot::channel();
    assert!(matches!(
        service.submit(Command::Authenticate(guest.token.clone(), reply)),
        Err(AuthError::Limited)
    ));
    drop(receiver);
    release.send(()).map_err(|()| AuthError::Unavailable)?;
    assert!(matches!(reservation.await?, Err(AuthError::Session)));
    tokio::time::timeout(Duration::from_secs(1), lease.revoked()).await?;
    assert!(!lease.is_valid());
    assert!(matches!(
        service.authenticate(guest.token).await,
        Err(AuthError::Session)
    ));
    runtime.shutdown().await?;
    database.pool().close().await;
    Ok(())
}

#[tokio::test]
async fn seat_grant_wins_fence_before_principal_rotation() -> TestResult {
    let disk = database::TemporaryDatabase::new()?;
    let database = Database::open(&disk.path()).await?;
    let policy = RequestPolicy::new(ORIGIN, TransportSecurity::Https)?;
    let (service, mut runtime) =
        AuthRuntime::start(&database, policy, Arc::new(SystemClock)).await?;
    let bootstrap = service.session(None, IP).await?;
    let guest = service
        .mutate(request(&bootstrap.token, Mutation::Guest)?)
        .await?;
    let room: RoomId = "00000000-0000-4000-8000-000000000001".parse()?;
    let (seat_reply, seat) = oneshot::channel();
    service.submit(Command::Reserve(guest.token.clone(), room, seat_reply))?;
    let result = service
        .mutate(request(&guest.token, Mutation::Logout)?)
        .await;
    assert!(matches!(result, Err(AuthError::Seated)));
    let seat = seat.await??;
    assert_eq!(
        seat.principal(),
        service.authenticate(guest.token.clone()).await?.principal()
    );
    drop(seat);
    let logged_out = service
        .mutate(request(&guest.token, Mutation::Logout)?)
        .await?;
    assert!(logged_out.principal.is_none());
    runtime.shutdown().await?;
    database.pool().close().await;
    Ok(())
}

#[tokio::test]
async fn dropping_runtime_drains_committed_logout_before_revoking_authority() -> TestResult {
    let disk = database::TemporaryDatabase::new()?;
    let database = Database::open(&disk.path()).await?;
    let policy = RequestPolicy::new(ORIGIN, TransportSecurity::Https)?;
    let (service, runtime) = AuthRuntime::start(&database, policy, Arc::new(SystemClock)).await?;
    let bootstrap = service.session(None, IP).await?;
    let account = service
        .mutate(request(
            &bootstrap.token,
            Mutation::Register {
                username: Username::parse("draining")?,
                display_name: DisplayName::parse("Draining")?,
                password: Password::account("correct horse battery")?,
            },
        )?)
        .await?;
    let mut lease = service.authenticate(account.token.clone()).await?;
    let (reached, committed) = oneshot::channel();
    let (release, resume) = oneshot::channel();
    service.submit(Command::AfterCommit(crate::auth::sessions::CommitBarrier {
        reached,
        release: resume,
    }))?;
    let (reply, result) = oneshot::channel();
    service.submit(Command::Mutate(
        request(&account.token, Mutation::Logout)?,
        reply,
    ))?;
    tokio::time::timeout(Duration::from_secs(10), committed).await??;

    drop(result);
    drop(runtime);
    release.send(()).map_err(|()| AuthError::Unavailable)?;

    tokio::time::timeout(Duration::from_secs(1), lease.revoked()).await?;
    assert!(!lease.is_valid());
    assert!(matches!(
        service.authenticate(account.token).await,
        Err(AuthError::Unavailable)
    ));
    let sessions: i64 = sqlx::query_scalar("SELECT count(*) FROM sessions")
        .fetch_one(database.pool())
        .await?;
    assert_eq!(sessions, 0);
    database.pool().close().await;
    Ok(())
}
