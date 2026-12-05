use super::Delivery;
use crate::{
    auth::{
        AuthMutation, AuthRuntime, AuthService, Mutation, MutationProof, RequestPolicy,
        SystemClock, TransportSecurity, test_database::TemporaryDatabase,
    },
    db::Database,
    engine::{ids::CommandId, money::Revision},
    protocol::{dto::counts::V1, events::ServerMessage},
    ws::{
        actor::RoomActor,
        admission::{AdmissionContext, CreateRoom},
        clock::TokioClock,
        nlhe::NlheGame,
        nlhe_transport::NlheTransport,
        registry::RoomRegistry,
        settings::{RoomSettings, RoomSettingsInput},
        transport::{Operation, WireRequest},
    },
};
use futures_util::FutureExt;
use std::{panic::AssertUnwindSafe, sync::Arc};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[tokio::test]
async fn queued_old_ack_and_terminal_preserve_fifo_when_new_room_binds_before_first_pop()
-> TestResult {
    let origin = "https://poker.example";
    let policy = RequestPolicy::new(origin, TransportSecurity::Https)?;
    let disk = TemporaryDatabase::new()?;
    let database = Database::open(&disk.path()).await?;
    let (service, mut runtime) =
        match AuthRuntime::start(&database, policy, Arc::new(SystemClock)).await {
            Ok(owners) => owners,
            Err(error) => {
                database.pool().close().await;
                return Err(error.into());
            }
        };
    let registry = RoomRegistry::new(database.clone(), service.clone());
    let result = AssertUnwindSafe(async {
        let context = guest_context(&service, origin).await?;
        rebind_before_first_pop(&registry, context).await
    })
    .catch_unwind()
    .await;
    drop((registry, service));
    let shutdown = runtime.shutdown().await;
    database.pool().close().await;
    shutdown?;
    match result {
        Ok(result) => result,
        Err(panic) => std::panic::resume_unwind(panic),
    }
}

async fn guest_context(
    service: &AuthService,
    origin: &str,
) -> Result<AdmissionContext, Box<dyn std::error::Error>> {
    let address = "127.0.0.1".parse()?;
    let bootstrap = service.session(None, address).await?.token;
    let token = service
        .mutate(AuthMutation {
            proof: MutationProof::new(
                bootstrap.clone(),
                [origin, "application/json", bootstrap.csrf().expose()],
            )?,
            mutation: Mutation::Guest,
            address,
        })
        .await?
        .token;
    Ok(AdmissionContext { token, address })
}

async fn rebind_before_first_pop(registry: &RoomRegistry, context: AdmissionContext) -> TestResult {
    let AdmissionContext { token, address } = context;
    let old_member = registry
        .create(
            AdmissionContext {
                token: token.clone(),
                address,
            },
            CreateRoom {
                hidden: false,
                settings: RoomSettings::parse(RoomSettingsInput::defaults("Old binding")?)?,
                password: None,
            },
        )
        .await?
        .handle;
    let (mut old_actor, old_handle, old_settlements) = RoomActor::attach(
        &old_member,
        |settings, grants| NlheGame::new(settings, grants, None),
        Arc::new(TokioClock),
    )?;
    let delivery = Arc::new(Delivery::new(old_member.session.clone()));
    assert!(delivery.bind(old_member.clone()));
    let old = old_member.identity();
    let command = CommandId::from_uuid(uuid::Uuid::nil());
    old_actor.wire(WireRequest {
        command: command.into(),
        session: delivery.session.clone(),
        operation: Operation::Close,
        delivery: Arc::clone(&delivery),
    });
    assert!(old_actor.finalize_close()?);
    assert!(old_actor.members.is_empty());
    assert!(old_member.seat().is_err());
    let expected_ack = ServerMessage::CommandResult {
        protocol_version: V1,
        command_id: command.into(),
        revision: Revision::new(1).into(),
        status: crate::protocol::events::CommandStatus::Accepted {},
    };
    let expected_terminal = ServerMessage::RoomClosed {
        protocol_version: V1,
        room_id: old.room_id.into(),
        incarnation_id: old.incarnation_id.into(),
        revision: Revision::new(1).into(),
    };
    let new = registry
        .create(
            AdmissionContext { token, address },
            CreateRoom {
                hidden: false,
                settings: RoomSettings::parse(RoomSettingsInput::defaults("New binding")?)?,
                password: None,
            },
        )
        .await?
        .handle;
    assert_ne!(new.identity().room_id, old.room_id);
    assert_ne!(new.identity().incarnation_id, old.incarnation_id);
    assert_eq!(new.session.principal(), delivery.session.principal());
    let authorized = registry.member(&delivery.session, new.identity())?;
    assert!(authorized.seat()?.admin);
    let (mut actor, new_handle, settlements) = RoomActor::attach(
        &new,
        |settings, grants| NlheGame::new(settings, grants, None),
        Arc::new(TokioClock),
    )?;
    actor.enable_transport::<NlheTransport>(&new_handle)?;

    assert!(delivery.bind(authorized.clone()));
    let snapshot = actor.wire_snapshot(&delivery.session)?;
    assert_eq!(snapshot.room_id.0, new.identity().room_id);
    assert_eq!(snapshot.incarnation_id.0, new.identity().incarnation_id);
    let new_frame = ServerMessage::RoomSnapshot {
        protocol_version: V1,
        snapshot,
    };
    delivery.push(&new_frame);

    assert_eq!(delivery.pop(), Some(serde_json::to_string(&expected_ack)?));
    assert_eq!(
        delivery.pop(),
        Some(serde_json::to_string(&expected_terminal)?)
    );
    assert_eq!(delivery.pop(), Some(serde_json::to_string(&new_frame)?));
    assert!(delivery.pop().is_none());
    assert!(delivery.is_open());
    assert!(authorized.seat()?.admin);
    {
        let pending = delivery.pending.lock().map_err(|_| "pending")?;
        assert!(pending.binding.matches(new.identity()));
        assert!(matches!(
            pending.binding.authority(),
            super::Authority::Live
        ));
        drop(pending);
    }
    delivery.close();
    drop((actor, new_handle, settlements, delivery, new, authorized));
    drop((old_actor, old_handle, old_settlements, old_member));
    Ok(())
}
