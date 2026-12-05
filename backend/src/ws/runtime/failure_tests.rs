use super::*;
use crate::{
    auth::{
        AuthMutation, AuthRuntime, Mutation, MutationProof, RequestPolicy, SystemClock,
        TransportSecurity, test_database::TemporaryDatabase,
    },
    db::Database,
    ws::settings::{RoomSettings, RoomSettingsInput},
};

#[tokio::test]
async fn factory_rejection_retires_publication_and_releases_creator_lease()
-> Result<(), Box<dyn std::error::Error>> {
    let disk = TemporaryDatabase::new()?;
    let database = Database::open(&disk.path()).await?;
    let origin = "https://poker.example";
    let (auth, mut auth_owner) = AuthRuntime::start(
        &database,
        RequestPolicy::new(origin, TransportSecurity::Https)?,
        Arc::new(SystemClock),
    )
    .await?;
    let address = "127.0.0.1".parse()?;
    let bootstrap = auth.session(None, address).await?;
    let token = auth
        .mutate(AuthMutation {
            proof: MutationProof::new(
                bootstrap.token.clone(),
                [origin, "application/json", bootstrap.token.csrf().expose()],
            )?,
            mutation: Mutation::Guest,
            address,
        })
        .await?
        .token;
    let session = auth.authenticate(token.clone()).await?;
    let registry = RoomRegistry::new(database.clone(), auth);
    let settings = RoomSettings::parse(RoomSettingsInput::defaults("Rejected factory")?)?;
    let admission = registry
        .create(
            AdmissionContext {
                token: token.clone(),
                address,
            },
            CreateRoom {
                hidden: false,
                settings: settings.clone(),
                password: None,
            },
        )
        .await?;
    let guard = Retirement::new(registry.clone(), &admission.handle);

    let rejected = RoomActor::<NlheGame>::attach(
        &admission.handle,
        |_, _| Err(ActorError::Invariant),
        Arc::new(TokioClock),
    );
    drop(guard);

    assert!(matches!(rejected, Err(ActorError::Invariant)));
    assert_eq!(registry.room_count(&session)?, 0);
    assert!(admission.handle.seat().is_err());
    let replacement = registry
        .create(
            AdmissionContext { token, address },
            CreateRoom {
                hidden: false,
                settings,
                password: None,
            },
        )
        .await?;
    assert!(replacement.granted);
    drop((admission, replacement, registry));
    auth_owner.shutdown().await?;
    database.pool().close().await;
    Ok(())
}
