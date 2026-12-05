use crate::{rooms, socket, wire};
use openholdem_backend::{
    auth::{
        AuthError, Clock, DisplayName, Mutation, Password, RequestPolicy, Timestamp,
        TransportSecurity, Username,
    },
    db::persistence::{CompletionHooks, PersistenceCoordinator},
    engine::{ids::HandId, nlhe::betting::Action},
    protocol::{
        dto::views::{Phase, RoomSnapshot},
        events::{ChangeKind, ServerMessage},
    },
    ws::{
        RoomHandle,
        commands::ActionContext,
        handler::{self, WsState},
        nlhe::{NlheAction, NlheAdapter},
        runtime::{CreatedRoom, RoomRuntime, RoomService},
    },
};
use std::{
    net::SocketAddr,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};
use tokio::task::JoinSet;

pub type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
pub const COMPLETED_AT: u64 = 1_800_000_000;

#[derive(Debug)]
pub struct WallClock(pub AtomicU64);
impl Clock for WallClock {
    fn now(&self) -> std::result::Result<Timestamp, AuthError> {
        Timestamp::new(self.0.load(Ordering::SeqCst))
    }
}

pub struct Harness {
    pub fixture: rooms::Fixture,
    pub service: RoomService,
    pub owner: RoomRuntime,
    pub writer: Option<PersistenceCoordinator>,
    pub clock: Arc<WallClock>,
    server: JoinSet<std::io::Result<()>>,
    address: SocketAddr,
}

impl Harness {
    pub async fn new(hooks: impl CompletionHooks) -> Result<Self> {
        let clock = Arc::new(WallClock(AtomicU64::new(COMPLETED_AT)));
        let fixture = rooms::Fixture::new().await?;
        let writer = PersistenceCoordinator::with_hooks(fixture.database.clone(), hooks);
        let (service, owner) =
            RoomRuntime::start_durable(fixture.registry.clone(), writer.client(), clock.clone());
        let app = handler::router(WsState::with_rooms(
            service.clone(),
            RequestPolicy::new("https://poker.example", TransportSecurity::Https)?,
        ));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?;
        let mut server = JoinSet::new();
        server.spawn(async move {
            axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await
        });
        Ok(Self {
            fixture,
            service,
            owner,
            writer: Some(writer),
            clock,
            server,
            address,
        })
    }

    pub async fn hand(&mut self, registered: Option<&str>) -> Result<Hand> {
        let creator = match registered {
            Some(name) => {
                self.fixture
                    .identity(Mutation::Register {
                        username: Username::parse(name)?,
                        display_name: DisplayName::parse(name)?,
                        password: Password::account("account password")?,
                    })
                    .await?
            }
            None => self.fixture.guest().await?,
        };
        let guest = self.fixture.guest().await?;
        let request = rooms::creation("Durable hand", 2)?;
        let created = self
            .service
            .create(self.fixture.context(&creator), request)
            .await?;
        let member = self
            .service
            .join(
                self.fixture.context(&guest),
                rooms::join(created.admission.handle.identity()),
            )
            .await?
            .handle;
        let mut socket = socket::connect(self.address, &creator).await?;
        wire::subscribe(&mut socket, created.admission.handle.identity()).await?;
        created.actor.start(&created.admission.handle).await?;
        let snapshot = match socket::receive(&mut socket).await? {
            ServerMessage::RoomUpdated {
                change_kind: ChangeKind::HandStarted,
                snapshot,
                ..
            } => snapshot,
            other => return Err(format!("expected hand start, got {other:?}").into()),
        };
        Ok(Hand {
            id: snapshot.hand_id.ok_or("hand id")?.0,
            created,
            member,
            socket,
        })
    }

    pub async fn close(mut self) -> Result {
        let rooms = self.owner.shutdown().await;
        let writer = match self.writer {
            Some(writer) => writer.shutdown().await,
            None => Ok(()),
        };
        self.server.shutdown().await;
        let auth = self.fixture.close().await;
        assert!(rooms?.is_empty());
        writer?;
        auth
    }
}

pub struct Hand {
    pub id: HandId,
    pub created: CreatedRoom,
    member: RoomHandle,
    pub socket: socket::Socket,
}

impl Hand {
    pub async fn fold(&self) -> Result {
        let admin = &self.created.admission.handle;
        let snapshot = self.created.actor.snapshot::<NlheAdapter>(admin).await?;
        let turn = snapshot.turn.ok_or("turn")?;
        let folder = [admin, &self.member]
            .into_iter()
            .find(|member| {
                member
                    .seat()
                    .is_ok_and(|seat| seat.player_id == turn.player)
            })
            .ok_or("folder")?;
        self.created
            .actor
            .action::<NlheAdapter>(
                folder,
                (
                    ActionContext {
                        room: snapshot.room,
                        revision: snapshot.revision,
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
        Ok(())
    }

    pub async fn phase(&mut self, expected: Phase) -> Result<RoomSnapshot> {
        loop {
            match socket::receive(&mut self.socket).await? {
                ServerMessage::RoomUpdated { snapshot, .. } if snapshot.phase == expected => {
                    return Ok(snapshot);
                }
                ServerMessage::RoomUpdated {
                    change_kind: ChangeKind::StateChanged,
                    ..
                } => {}
                other => {
                    return Err(
                        format!("unexpected event before phase {expected:?}: {other:?}").into(),
                    );
                }
            }
        }
    }

    pub async fn completed(&mut self) -> Result<RoomSnapshot> {
        loop {
            match socket::receive(&mut self.socket).await? {
                ServerMessage::RoomUpdated {
                    change_kind: ChangeKind::HandCompleted,
                    snapshot,
                    ..
                } => return Ok(snapshot),
                ServerMessage::RoomUpdated {
                    change_kind: ChangeKind::StateChanged,
                    ..
                } => {}
                other => {
                    return Err(format!("unexpected event before completion: {other:?}").into());
                }
            }
        }
    }
}
