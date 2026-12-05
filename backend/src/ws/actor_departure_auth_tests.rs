use super::*;
use crate::{
    auth::{
        AuthError, AuthMutation, AuthRuntime, AuthService, Clock, Mutation, MutationProof,
        RequestPolicy, SessionToken, Timestamp, TransportSecurity,
        test_database::TemporaryDatabase,
    },
    db::Database,
    protocol::events::ServerMessage,
    ws::{
        admission::{AdmissionContext, CreateRoom, JoinRoom, JoinTarget},
        clock::TokioClock,
        delivery::Delivery,
        nlhe::NlheGame,
        nlhe_transport::NlheTransport,
        registry::RoomRegistry,
        settings::{RoomSettings, RoomSettingsInput},
    },
};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

type TestResult = Result<(), Box<dyn std::error::Error>>;
const ORIGIN: &str = "https://poker.example";
const EXPIRY: u64 = 10 + 86_400;

#[derive(Debug)]
struct BoundaryClock {
    seconds: AtomicU64,
    advance: AtomicBool,
}

impl Clock for BoundaryClock {
    fn now(&self) -> Result<Timestamp, AuthError> {
        let advance = u64::from(self.advance.swap(false, Ordering::SeqCst));
        Timestamp::new(self.seconds.fetch_add(advance, Ordering::SeqCst))
    }
}

async fn guest(service: &AuthService) -> Result<SessionToken, Box<dyn std::error::Error>> {
    let address = "127.0.0.1".parse()?;
    let token = service.session(None, address).await?.token;
    Ok(service
        .mutate(AuthMutation {
            proof: MutationProof::new(
                token.clone(),
                [ORIGIN, "application/json", token.csrf().expose()],
            )?,
            mutation: Mutation::Guest,
            address,
        })
        .await?
        .token)
}

#[tokio::test]
async fn departure_publication_continues_when_recipient_expires_during_authorization() -> TestResult
{
    let disk = TemporaryDatabase::new()?;
    let database = Database::open(&disk.path()).await?;
    let clock = Arc::new(BoundaryClock {
        seconds: AtomicU64::new(10),
        advance: AtomicBool::new(false),
    });
    let (service, mut runtime) = AuthRuntime::start(
        &database,
        RequestPolicy::new(ORIGIN, TransportSecurity::Https)?,
        clock.clone(),
    )
    .await?;
    let registry = RoomRegistry::new(database.clone(), service.clone());
    let observations = async {
        let expired_token = guest(&service).await?;
        clock.seconds.store(11, Ordering::SeqCst);
        let healthy_token = guest(&service).await?;
        let address = "127.0.0.1".parse()?;
        let context = |token| AdmissionContext { token, address };
        let healthy = registry
            .create(
                context(healthy_token),
                CreateRoom {
                    hidden: false,
                    settings: RoomSettings::parse(RoomSettingsInput::defaults("Expiry")?)?,
                    password: None,
                },
            )
            .await?
            .handle;
        let expired = registry
            .join(
                context(expired_token),
                JoinRoom {
                    target: JoinTarget::Room(healthy.identity()),
                    password: None,
                    buy_in: None,
                },
            )
            .await?
            .handle;
        let (mut actor, handle, _) = RoomActor::attach(
            &healthy,
            |settings, grants| NlheGame::new(settings, grants, None),
            Arc::new(TokioClock),
        )?;
        actor.enable_transport::<NlheTransport>(&handle)?;
        let expired_sink = Arc::new(Delivery::new(expired.session.clone()));
        let healthy_sink = Arc::new(Delivery::new(healthy.session.clone()));
        actor.subscribers = vec![Arc::downgrade(&expired_sink), Arc::downgrade(&healthy_sink)];
        clock.seconds.store(EXPIRY - 1, Ordering::SeqCst);
        let initially_valid = expired.session.is_valid() && healthy.session.is_valid();
        clock.advance.store(true, Ordering::SeqCst);

        let publication = actor.publish_departure_transport();

        let expired_authority = actor.wire_snapshot(&expired.session);
        let healthy_valid = healthy.session.is_valid();
        let healthy_frame = healthy_sink.pop();
        let expired_frame = expired_sink.pop();
        let healthy_player = healthy.session.principal().player_id();
        Ok::<_, Box<dyn std::error::Error>>((
            publication,
            initially_valid,
            expired_authority,
            healthy_valid,
            healthy_frame,
            expired_frame,
            healthy_player,
        ))
    }
    .await;
    runtime.shutdown().await?;
    database.pool().close().await;
    drop((registry, service, runtime, database, disk));
    let (publication, initially_valid, expired, healthy_valid, frame, expired_frame, player) =
        observations?;
    assert!(initially_valid);
    assert!(matches!(expired, Err(ActorError::Forbidden)));
    assert!(healthy_valid);
    assert!(expired_frame.is_none());
    assert!(
        publication.is_ok(),
        "publication failed: {publication:?}; healthy frame present: {}",
        frame.is_some()
    );
    let message: ServerMessage = serde_json::from_str(&frame.ok_or("healthy frame missing")?)?;
    assert!(matches!(
        message,
        ServerMessage::RoomUpdated { change_kind: ChangeKind::StateChanged, snapshot, .. }
            if snapshot.recipient.player_id == player.into()
    ));
    Ok(())
}
