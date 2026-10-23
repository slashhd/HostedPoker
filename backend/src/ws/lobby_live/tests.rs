use super::*;
#[path = "poison_tests.rs"]
mod poison;
use crate::{
    auth::{
        AuthMutation, AuthRuntime, Mutation, MutationProof, RequestPolicy, SystemClock,
        TransportSecurity,
    },
    db::Database,
};
use std::time::Duration;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

struct Fixture {
    registry: RoomRegistry,
    session: crate::auth::SessionLease,
    runtime: AuthRuntime,
    database: Database,
    _disk: crate::auth::test_database::TemporaryDatabase,
}

impl Fixture {
    async fn new() -> Result<Self> {
        let disk = crate::auth::test_database::TemporaryDatabase::new()?;
        let database = Database::open(&disk.path()).await?;
        let origin = "https://poker.example";
        let (auth, runtime) = AuthRuntime::start(
            &database,
            RequestPolicy::new(origin, TransportSecurity::Https)?,
            Arc::new(SystemClock),
        )
        .await?;
        let address = "127.0.0.1".parse()?;
        let token = auth.session(None, address).await?.token;
        let token = auth
            .mutate(AuthMutation {
                proof: MutationProof::new(
                    token.clone(),
                    [origin, "application/json", token.csrf().expose()],
                )?,
                mutation: Mutation::Guest,
                address,
            })
            .await?
            .token;
        let session = auth.authenticate(token).await?;
        Ok(Self {
            registry: RoomRegistry::new(database.clone(), auth),
            session,
            runtime,
            database,
            _disk: disk,
        })
    }

    async fn close(mut self) -> Result {
        drop(self.registry);
        self.runtime.shutdown().await?;
        self.database.pool().close().await;
        Ok(())
    }
}

fn command(value: u128) -> CommandId {
    CommandId(crate::engine::ids::CommandId::from_uuid(
        uuid::Uuid::from_u128(value),
    ))
}

#[tokio::test]
async fn lobby_fanout_preserves_critical_fifo_and_isolates_a_full_subscriber_queue() -> Result {
    let fixture = Fixture::new().await?;
    let slow = Arc::new(Delivery::new(fixture.session.clone()));
    let fast = Arc::new(Delivery::new(fixture.session.clone()));
    let critical = |value| ServerMessage::CommandResult {
        protocol_version: V1,
        command_id: command(value),
        revision: crate::engine::money::Revision::new(0).into(),
        status: CommandStatus::Accepted {},
    };
    for index in 0..crate::ws::outbound::CAPACITY {
        slow.push(&critical(u128::try_from(index)?));
    }
    fast.push(&critical(100));
    fast.push(&critical(101));
    fast.ready.notified().await;
    fixture.registry.register_lobby(command(200), &slow)?;
    fixture.registry.register_lobby(command(201), &fast)?;
    tokio::time::timeout(Duration::from_secs(5), fast.ready.notified()).await?;
    assert!(!slow.is_open());
    for value in [100, 101] {
        assert_eq!(fast.pop(), Some(serde_json::to_string(&critical(value))?));
    }
    let snapshot: ServerMessage = serde_json::from_str(&fast.pop().ok_or("snapshot")?)?;
    assert!(matches!(snapshot, ServerMessage::LobbySnapshot { .. }));
    let acknowledgement: ServerMessage =
        serde_json::from_str(&fast.pop().ok_or("acknowledgement")?)?;
    assert!(
        matches!(acknowledgement, ServerMessage::CommandResult { command_id, status: CommandStatus::Accepted {}, .. } if command_id == command(201))
    );
    assert!(fast.is_open());
    assert!(fast.pop().is_none());
    fixture.close().await
}

#[tokio::test]
async fn in_flight_commands_share_the_pending_bound_and_failure_fits_the_queue() -> Result {
    let fixture = Fixture::new().await?;
    let delivery = Arc::new(Delivery::new(fixture.session.clone()));
    let queued = ServerMessage::Error {
        protocol_version: V1,
        error: ProtocolError::InvalidMessage {},
    };
    for _ in 0..crate::ws::outbound::CAPACITY - PENDING {
        delivery.push(&queued);
    }
    for index in 0..PENDING / 2 {
        fixture
            .registry
            .register_lobby(command(u128::try_from(index)?), &delivery)?;
    }
    let recipients = fixture.registry.lobby.take();
    for index in PENDING / 2..PENDING {
        fixture
            .registry
            .register_lobby(command(u128::try_from(index)?), &delivery)?;
    }
    assert!(matches!(
        fixture.registry.register_lobby(command(100), &delivery),
        Err(ProtocolError::RateLimited {})
    ));
    fixture.registry.lobby.fail(recipients);
    assert!(delivery.is_open());
    for _ in 0..crate::ws::outbound::CAPACITY - PENDING {
        assert_eq!(delivery.pop(), Some(serde_json::to_string(&queued)?));
    }
    for index in 0..PENDING {
        let text = delivery.pop().ok_or("missing rejected acknowledgement")?;
        match serde_json::from_str(&text)? {
            ServerMessage::CommandResult {
                command_id,
                status:
                    CommandStatus::Rejected {
                        error: ProtocolError::RoomUnavailable {},
                    },
                ..
            } => assert_eq!(command_id, command(u128::try_from(index)?)),
            other => return Err(format!("unexpected {other:?}").into()),
        }
    }
    assert!(delivery.pop().is_none());
    assert!(delivery.is_open());
    assert!(
        fixture
            .registry
            .lobby
            .state
            .lock()
            .map_err(|_| "broker")?
            .subscribers
            .is_empty()
    );
    fixture.close().await
}

#[tokio::test]
async fn subscribers_are_bounded_pruned_and_share_one_lazy_producer() -> Result {
    let Fixture {
        registry,
        session,
        mut runtime,
        database,
        _disk: disk,
    } = Fixture::new().await?;
    assert!(
        registry
            .lobby
            .state
            .lock()
            .map_err(|_| "broker")?
            .task
            .is_none()
    );
    let mut deliveries = Vec::new();
    for index in 0..SUBSCRIBERS {
        let delivery = Arc::new(Delivery::new(session.clone()));
        registry.register_lobby(command(u128::try_from(index)?), &delivery)?;
        deliveries.push(delivery);
    }
    assert_eq!(
        deliveries
            .iter()
            .filter(|delivery| delivery.is_open())
            .count(),
        SUBSCRIBERS
    );
    let task = registry
        .lobby
        .state
        .lock()
        .map_err(|_| "broker")?
        .task
        .clone()
        .ok_or("producer")?;
    let extra = Arc::new(Delivery::new(session.clone()));
    assert!(matches!(
        registry.register_lobby(command(1000), &extra),
        Err(ProtocolError::RateLimited {})
    ));
    deliveries.clear();
    registry.register_lobby(command(1001), &extra)?;
    {
        let state = registry.lobby.state.lock().map_err(|_| "broker")?;
        assert_eq!(state.subscribers.len(), 1);
        assert_eq!(state.task.as_ref().ok_or("producer")?.id(), task.id());
    }
    tokio::time::timeout(Duration::from_secs(5), extra.ready.notified()).await?;
    assert!(extra.pop().is_some());
    assert!(extra.pop().is_some());
    assert!(extra.pop().is_none());
    let broker = Arc::downgrade(&registry.lobby);
    let state = Arc::downgrade(&registry.state);
    let jobs = Arc::downgrade(&registry.jobs);
    drop(registry);
    assert!(broker.upgrade().is_none());
    assert!(state.upgrade().is_none());
    assert!(jobs.upgrade().is_none());
    assert!(!extra.is_open());
    runtime.shutdown().await?;
    database.pool().close().await;
    drop(disk);
    Ok(())
}
