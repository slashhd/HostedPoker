//! Trusted-library administration consumer with independent wire observations.

#[path = "../tests/support/database.rs"]
mod database;
#[path = "support/admin_socket.rs"]
mod wire;

use futures_util::SinkExt;
use openholdem_backend::{
    auth::{
        AuthMutation, AuthRuntime, AuthService, Mutation, MutationProof, RequestPolicy,
        SessionLease, SessionToken, SystemClock, TransportSecurity,
    },
    db::Database,
    engine::nlhe::betting::Action,
    protocol::{dto::views::Phase, events::ServerMessage},
    ws::{
        RoomHandle,
        actor::RoomActor,
        admission::{AdmissionContext, CreateRoom, JoinRoom, JoinTarget},
        clock::TokioClock,
        commands::{ActionContext, ActorError},
        handler::{self, WsState},
        mailbox::ActorHandle,
        nlhe::{NlheAction, NlheAdapter, NlheGame},
        nlhe_transport::NlheTransport,
        registry::RoomRegistry,
        settings::{RoomSettings, RoomSettingsInput},
        settlement_port::SettlementRequest,
    },
};
use serde_json::json;
use std::{net::SocketAddr, sync::Arc, time::Duration};
use tokio_tungstenite::tungstenite::Message;
use wire::{phase, receive};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

struct Table {
    members: [RoomHandle; 2],
    handle: ActorHandle<NlheGame>,
    settlements: tokio::sync::mpsc::Receiver<SettlementRequest>,
    observer: SessionLease,
}

#[tokio::main]
async fn main() -> Result {
    tokio::time::timeout(Duration::from_secs(20), consume()).await?
}

async fn consume() -> Result {
    let disk = database::TemporaryDatabase::new()?;
    let database = Database::open(&disk.path()).await?;
    let policy = RequestPolicy::new("https://poker.example", TransportSecurity::Https)?;
    let (auth, mut auth_owner) =
        AuthRuntime::start(&database, policy.clone(), Arc::new(SystemClock)).await?;
    let registry = RoomRegistry::new(database.clone(), auth.clone());
    let creator = guest(&auth).await?;
    let guest = guest(&auth).await?;
    let address = "127.0.0.1".parse()?;
    let owner = registry
        .create(
            AdmissionContext {
                token: creator.clone(),
                address,
            },
            CreateRoom {
                hidden: false,
                settings: RoomSettings::parse(RoomSettingsInput::defaults("Admin consumer")?)?,
                password: None,
            },
        )
        .await?
        .handle;
    let member = registry
        .join(
            AdmissionContext {
                token: guest,
                address,
            },
            JoinRoom {
                target: JoinTarget::Room(owner.identity()),
                password: None,
                buy_in: None,
            },
        )
        .await?
        .handle;
    let (mut actor, handle, settlements) = RoomActor::attach(
        &owner,
        |settings, grants| NlheGame::new(settings, grants, None),
        Arc::new(TokioClock),
    )?;
    actor.enable_transport::<NlheTransport>(&handle)?;
    let actor_task = tokio::spawn(actor.run());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let socket_address = listener.local_addr()?;
    let app = handler::router(WsState::new(auth.clone(), registry.clone(), policy));
    let server = tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
    });
    let mut socket = wire::connect(socket_address, &creator).await?;
    socket.send(Message::Text(json!({"type":"subscribe_room","protocolVersion":1,"commandId":"00000000-0000-0000-0000-000000000002","roomId":owner.identity().room_id.to_string(),"incarnationId":owner.identity().incarnation_id.to_string()}).to_string().into())).await?;
    assert!(matches!(
        receive(&mut socket).await?,
        ServerMessage::RoomSnapshot { .. }
    ));
    assert!(matches!(
        receive(&mut socket).await?,
        ServerMessage::CommandResult { .. }
    ));
    let mut table = Table {
        members: [owner, member],
        handle,
        settlements,
        observer: auth.authenticate(creator).await?,
    };
    table.exercise(&registry, &mut socket).await?;
    socket.close(None).await?;
    server.abort();
    assert!(server.await.is_err_and(|error| error.is_cancelled()));
    actor_task.abort();
    assert!(actor_task.await.is_err_and(|error| error.is_cancelled()));
    assert!(table.members.iter().all(|member| member.seat().is_err()));
    auth_owner.shutdown().await?;
    database.pool().close().await;
    drop(table);
    drop(registry);
    drop(database);
    drop(disk);
    println!(
        "public ActorHandle: unauthorized denial, immediate pause/start barrier, live turn preserved, exact receipt then paused, resume pending denied; real WS and lobby phases agree; socket closed, server/actor joined cancelled, seats released, auth stopped, DB pool closed, temporary directory dropped"
    );
    Ok(())
}

impl Table {
    async fn exercise(&mut self, registry: &RoomRegistry, socket: &mut wire::Socket) -> Result {
        let [owner, member] = &self.members;
        let handle = &self.handle;
        assert!(matches!(
            handle.pause(member).await,
            Err(ActorError::Forbidden)
        ));
        handle.pause(owner).await?;
        assert_eq!(phase(socket).await?, Phase::Paused {});
        assert_eq!(
            registry
                .lobby_snapshot(&self.observer)
                .await?
                .rooms
                .first()
                .ok_or("room")?
                .phase,
            Phase::Paused {}
        );
        assert!(matches!(handle.start(owner).await, Err(ActorError::Paused)));
        handle.resume(owner).await?;
        assert_eq!(phase(socket).await?, Phase::Waiting {});
        handle.start(owner).await?;
        assert_eq!(phase(socket).await?, Phase::Preflop {});
        let before = handle.snapshot::<NlheAdapter>(owner).await?;
        handle.pause(owner).await?;
        assert_eq!(phase(socket).await?, Phase::Preflop {});
        let requested = handle.snapshot::<NlheAdapter>(owner).await?;
        assert_eq!(requested.turn, before.turn);
        assert_eq!(requested.view, before.view);
        let turn = requested.turn.ok_or(ActorError::Stale)?;
        let acting = if owner.seat()?.player_id == turn.player {
            owner
        } else {
            member
        };
        handle
            .action::<NlheAdapter>(
                acting,
                (
                    ActionContext {
                        room: requested.room,
                        revision: requested.revision,
                        hand: turn.hand,
                        turn: turn.id,
                    },
                    NlheAction {
                        action: Action::Fold,
                        selection: None,
                    },
                ),
            )
            .await?;
        assert_eq!(phase(socket).await?, Phase::Settling {});
        let receipt = self.settlements.recv().await.ok_or("settlement request")?;
        assert!(matches!(
            handle.resume(owner).await,
            Err(ActorError::Settling)
        ));
        let identity = receipt.outcome().identity();
        assert!(receipt.acknowledge(identity));
        assert_eq!(phase(socket).await?, Phase::Paused {});
        let committed = handle.snapshot::<NlheAdapter>(owner).await?;
        assert!(!committed.settling && committed.view.last_result.is_some());
        assert_eq!(
            registry
                .lobby_snapshot(&self.observer)
                .await?
                .rooms
                .first()
                .ok_or("room")?
                .phase,
            committed.phase
        );
        handle.resume(owner).await?;
        assert_eq!(phase(socket).await?, Phase::ResultDisplay {});
        Ok(())
    }
}

async fn guest(auth: &AuthService) -> Result<SessionToken> {
    let address = "127.0.0.1".parse()?;
    let token = auth.session(None, address).await?.token;
    Ok(auth
        .mutate(AuthMutation {
            proof: MutationProof::new(
                token.clone(),
                [
                    "https://poker.example",
                    "application/json",
                    token.csrf().expose(),
                ],
            )?,
            mutation: Mutation::Guest,
            address,
        })
        .await?
        .token)
}
