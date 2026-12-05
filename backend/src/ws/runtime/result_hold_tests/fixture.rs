use super::super::{RoomRuntime, RoomService, settings_wire_fixture::guest_at};
use crate::{
    auth::{
        AuthRuntime, AuthService, RequestPolicy, SessionToken, SystemClock, TransportSecurity,
        test_database::TemporaryDatabase,
    },
    db::{Database, persistence::PersistenceCoordinator},
    engine::ids::PlayerId,
    protocol::{
        dto::{parse_client_message, views::RoomSnapshot},
        events::{ChangeKind, CommandStatus, ServerMessage},
    },
    ws::{
        RoomHandle,
        admission::{AdmissionContext, CreateRoom, JoinRoom, JoinTarget},
        codec,
        delivery::Delivery,
        handler::WsState,
        registry::RoomRegistry,
        settings::{RoomSettings, RoomSettingsInput},
    },
};
use serde_json::{Value, json};
use std::{sync::Arc, time::Duration};

pub(super) type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

pub(super) struct Fixture {
    pub database: Database,
    pub members: Vec<RoomHandle>,
    pub deliveries: Vec<Arc<Delivery>>,
    tokens: Vec<SessionToken>,
    service: RoomService,
    state: WsState,
    runtime: RoomRuntime,
    writer: PersistenceCoordinator,
    auth: AuthService,
    auth_owner: AuthRuntime,
    _disk: TemporaryDatabase,
    sequence: u128,
}

impl Fixture {
    pub async fn new() -> Result<Self> {
        let disk = TemporaryDatabase::new()?;
        let database = Database::open(&disk.path()).await?;
        let policy = RequestPolicy::new("https://poker.example", TransportSecurity::Https)?;
        let (auth, auth_owner) =
            AuthRuntime::start(&database, policy.clone(), Arc::new(SystemClock)).await?;
        let writer = PersistenceCoordinator::start(database.clone());
        let (service, runtime) = RoomRuntime::start_durable(
            RoomRegistry::new(database.clone(), auth.clone()),
            writer.client(),
            Arc::new(SystemClock),
        );
        let token = guest_at(&auth, "127.0.0.2".parse()?).await?;
        let input = RoomSettingsInput {
            timer_seconds: 37,
            visuals: false,
            ..RoomSettingsInput::defaults("Result hold")?
        };
        let created = service
            .create(
                AdmissionContext {
                    token: token.clone(),
                    address: "127.0.0.2".parse()?,
                },
                CreateRoom {
                    settings: RoomSettings::parse(input)?,
                    password: None,
                    hidden: false,
                },
            )
            .await?;
        let delivery = Arc::new(Delivery::new(auth.authenticate(token.clone()).await?));
        let mut fixture = Self {
            database,
            members: vec![created.admission.handle],
            deliveries: vec![delivery],
            tokens: vec![token],
            state: WsState::with_rooms(service.clone(), policy),
            service,
            runtime,
            writer,
            auth,
            auth_owner,
            _disk: disk,
            sequence: 100,
        };
        fixture.accept(0, json!({"type":"subscribe_room"})).await?;
        fixture.join().await?;
        Ok(fixture)
    }

    pub fn player(&self, index: usize) -> Result<PlayerId> {
        Ok(self
            .members
            .get(index)
            .ok_or("member")?
            .session
            .principal()
            .player_id())
    }

    pub async fn join(&mut self) -> Result {
        let address = std::net::IpAddr::from([
            127,
            0,
            0,
            u8::try_from(self.tokens.len())?
                .checked_add(2)
                .ok_or("address")?,
        ]);
        let token = guest_at(&self.auth, address).await?;
        let room = self.members.first().ok_or("host")?.identity();
        let member = self
            .service
            .join(
                AdmissionContext {
                    token: token.clone(),
                    address,
                },
                JoinRoom {
                    target: JoinTarget::Room(room),
                    password: None,
                    buy_in: None,
                },
            )
            .await?
            .handle;
        self.deliveries.push(Arc::new(Delivery::new(
            self.auth.authenticate(token.clone()).await?,
        )));
        self.tokens.push(token);
        self.members.push(member);
        self.accept(self.members.len() - 1, json!({"type":"subscribe_room"}))
            .await?;
        Ok(())
    }

    pub async fn rejoin(&mut self, index: usize) -> Result {
        let room = self.members.first().ok_or("host")?.identity();
        let token = self.tokens.get(index).ok_or("token")?.clone();
        let member = self
            .service
            .join(
                AdmissionContext {
                    token: token.clone(),
                    address: "127.0.0.9".parse()?,
                },
                JoinRoom {
                    target: JoinTarget::Room(room),
                    password: None,
                    buy_in: None,
                },
            )
            .await?
            .handle;
        *self.members.get_mut(index).ok_or("member")? = member;
        *self.deliveries.get_mut(index).ok_or("delivery")? =
            Arc::new(Delivery::new(self.auth.authenticate(token).await?));
        self.accept(index, json!({"type":"subscribe_room"})).await?;
        Ok(())
    }

    pub async fn command(
        &mut self,
        index: usize,
        fields: Value,
    ) -> Result<(CommandStatus, u64, Option<RoomSnapshot>)> {
        self.sequence = self.sequence.checked_add(1).ok_or("sequence")?;
        let id = uuid::Uuid::from_u128(self.sequence);
        let room = self.members.first().ok_or("host")?.identity();
        let mut message = fields;
        message.as_object_mut().ok_or("command")?.extend(
            json!({"protocolVersion":1,"commandId":id.to_string(),"roomId":room.room_id.to_string(),
                "incarnationId":room.incarnation_id.to_string()}).as_object().ok_or("envelope")?.clone());
        let delivery = self.deliveries.get(index).ok_or("delivery")?;
        codec::dispatch(
            parse_client_message(&message.to_string())?,
            &self.state,
            delivery,
        )?;
        let mut snapshot = None;
        loop {
            match receive(delivery).await? {
                ServerMessage::RoomSnapshot { snapshot: view, .. }
                | ServerMessage::RoomUpdated { snapshot: view, .. } => snapshot = Some(view),
                ServerMessage::CommandResult {
                    command_id,
                    status,
                    revision,
                    ..
                } => {
                    assert_eq!(*command_id.0.as_uuid(), id);
                    return Ok((status, revision.0.value(), snapshot));
                }
                other => return Err(format!("unexpected command event: {other:?}").into()),
            }
        }
    }

    pub async fn accept(&mut self, index: usize, fields: Value) -> Result<Option<RoomSnapshot>> {
        let (status, _, snapshot) = self.command(index, fields).await?;
        assert_eq!(status, CommandStatus::Accepted {});
        Ok(snapshot)
    }

    pub async fn snapshot(&mut self, index: usize) -> Result<RoomSnapshot> {
        self.accept(index, json!({"type":"request_snapshot"}))
            .await?
            .ok_or_else(|| "snapshot".into())
    }

    pub async fn action(&mut self, action: Value) -> Result {
        let snapshot = self.snapshot(0).await?;
        let turn = snapshot.turn.ok_or("turn")?;
        let index = self
            .members
            .iter()
            .position(|member| member.session.principal().player_id() == turn.player_id.0)
            .ok_or("actor")?;
        self.accept(
            index,
            json!({"type":"player_action", "revision":snapshot.revision,
            "handId":snapshot.hand_id, "turnId":turn.turn_id, "action":action}),
        )
        .await?;
        Ok(())
    }

    pub async fn completed(&self, index: usize) -> Result<RoomSnapshot> {
        let delivery = self.deliveries.get(index).ok_or("delivery")?;
        loop {
            match receive(delivery).await? {
                ServerMessage::RoomUpdated {
                    change_kind: ChangeKind::HandCompleted,
                    snapshot,
                    ..
                } => return Ok(snapshot),
                ServerMessage::RoomUpdated { .. } => {}
                other => return Err(format!("expected completion: {other:?}").into()),
            }
        }
    }

    pub async fn close(mut self) -> Result {
        assert!(self.runtime.shutdown().await?.is_empty());
        self.writer.shutdown().await?;
        self.auth_owner.shutdown().await?;
        self.database.pool().close().await;
        Ok(())
    }
}

pub(super) async fn receive(delivery: &Delivery) -> Result<ServerMessage> {
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let ready = delivery.ready.notified();
            if let Some(text) = delivery.pop() {
                return Ok(serde_json::from_str(&text)?);
            }
            if !delivery.is_open() {
                return Err("delivery closed".into());
            }
            ready.await;
        }
    })
    .await?
}
