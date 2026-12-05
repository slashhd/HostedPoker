use super::*;
use crate::{
    auth::{
        AuthMutation, AuthRuntime, AuthService, Mutation, MutationProof, RequestPolicy,
        SessionToken, SystemClock, TransportSecurity, test_database::TemporaryDatabase,
    },
    db::Database,
    ws::{
        RoomHandle,
        nlhe::NlheAdapter,
        settings::{RoomSettings, RoomSettingsInput},
    },
};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

#[tokio::test]
async fn jobs_budget_and_owner_drop_during_preflight_cannot_mutate_or_pin_startup() -> Result {
    let disk = TemporaryDatabase::new()?;
    let database = Database::open(&disk.path()).await?;
    let (auth, mut auth_owner) = AuthRuntime::start(
        &database,
        RequestPolicy::new("https://poker.example", TransportSecurity::Https)?,
        Arc::new(SystemClock),
    )
    .await?;
    let token = guest(&auth).await?;
    let registry = RoomRegistry::new(database.clone(), auth.clone());
    let original = settings("Original")?;
    let admission = registry
        .create(
            AdmissionContext {
                token,
                address: "127.0.0.1".parse()?,
            },
            CreateRoom {
                hidden: false,
                settings: original,
                password: None,
            },
        )
        .await?;
    let member = &admission.handle;
    let (actor, handle, settlements) = RoomActor::attach(
        member,
        |settings, grants| NlheGame::new(settings, grants, None),
        Arc::new(TokioClock),
    )?;
    let (service, owner) = RoomRuntime::start(registry.clone());
    let budget = registry.jobs.try_acquire_many(128)?;

    let limited = service
        .update_settings(&handle, member, settings("Limited")?)
        .await;

    assert!(matches!(
        limited,
        Err(RuntimeError::Admission(AdmissionError::Limited))
    ));
    assert_eq!(registry.jobs.available_permits(), 0);
    assert_eq!(member.settings()?.name(), "Original");
    assert_eq!(member.seat()?.stack.value(), 2000);
    drop(budget);
    {
        let candidate = settings("Cancelled")?;
        let mut update = Box::pin(service.update_settings(&handle, member, candidate));
        poll_once(&mut update).await;
        assert_eq!(registry.jobs.available_permits(), 127);
    }
    assert_eq!(registry.jobs.available_permits(), 128);
    let clone = service.clone();
    let state = owner.state.clone();
    let candidate = settings("Stopped")?;
    let mut update = Box::pin(clone.update_settings(&handle, member, candidate));
    poll_once(&mut update).await;
    assert_eq!(registry.jobs.available_permits(), 127);
    drop(owner);
    assert_eq!(Arc::strong_count(&state), 1);
    drop(state);
    let task = tokio::spawn(actor.run());
    assert!(matches!(update.await, Err(RuntimeError::Stopped)));
    drop(clone);
    assert_eq!(registry.jobs.available_permits(), 128);
    assert_eq!(member.settings()?.name(), "Original");
    let snapshot = handle.snapshot::<NlheAdapter>(member).await?;
    assert_eq!(snapshot.revision.value(), 0);
    let result = wrong_member(&registry, &handle, member).await;
    task.abort();
    assert!(task.await.is_err_and(|error| error.is_cancelled()));
    drop((settlements, admission, registry));
    auth_owner.shutdown().await?;
    database.pool().close().await;
    result
}

async fn wrong_member(
    registry: &RoomRegistry,
    handle: &ActorHandle<NlheGame>,
    member: &RoomHandle,
) -> Result {
    let token = guest(&registry.auth).await?;
    let wrong = RoomHandle {
        room: Arc::clone(&member.room),
        session: registry.auth.authenticate(token).await?,
    };
    let (service, mut owner) = RoomRuntime::start(registry.clone());
    let candidate = settings("Wrong member")?;
    assert!(matches!(
        service.update_settings(handle, &wrong, candidate).await,
        Err(RuntimeError::Actor(ActorError::Forbidden))
    ));
    assert_eq!(member.settings()?.name(), "Original");
    assert!(owner.shutdown().await?.is_empty());
    Ok(())
}

async fn guest(auth: &AuthService) -> Result<SessionToken> {
    let address = "127.0.0.1".parse()?;
    let bootstrap = auth.session(None, address).await?;
    Ok(auth
        .mutate(AuthMutation {
            proof: MutationProof::new(
                bootstrap.token.clone(),
                [
                    "https://poker.example",
                    "application/json",
                    bootstrap.token.csrf().expose(),
                ],
            )?,
            mutation: Mutation::Guest,
            address,
        })
        .await?
        .token)
}

fn settings(name: &str) -> Result<RoomSettings> {
    Ok(RoomSettings::parse(RoomSettingsInput::defaults(name)?)?)
}

async fn poll_once<F: std::future::Future + Unpin>(future: &mut F) {
    std::future::poll_fn(|context| {
        assert!(std::pin::Pin::new(&mut *future).poll(context).is_pending());
        std::task::Poll::Ready(())
    })
    .await;
}
