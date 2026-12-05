use super::{RoomRuntime, RoomService, settings_test_probe::Probe};
use crate::{
    api::{self, ApiState},
    auth::{
        AuthMutation, AuthRuntime, Mutation, MutationProof, RequestPolicy, SessionToken,
        SystemClock, TransportSecurity, test_database::TemporaryDatabase,
    },
    db::Database,
    protocol::{dto::rest::RestResponse, events::ServerMessage},
    ws::{
        RoomIdentity,
        handler::{self, WsState},
        registry::RoomRegistry,
    },
};
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use std::{net::SocketAddr, sync::Arc, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    task::JoinHandle,
};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream,
    tungstenite::{Message, client::IntoClientRequest},
};

pub(super) type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
pub(super) type Socket = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;
pub(super) const BOUND: Duration = Duration::from_secs(10);

pub(super) struct Fixture {
    pub service: RoomService,
    pub registry: RoomRegistry,
    pub owner: Option<RoomRuntime>,
    pub probe: Arc<Probe>,
    pub auth: crate::auth::AuthService,
    pub(super) auth_owner: Option<AuthRuntime>,
    pub(super) database: Database,
    _disk: TemporaryDatabase,
    pub(super) server: JoinHandle<std::io::Result<()>>,
    pub(super) address: SocketAddr,
    pub token: SessionToken,
    pub socket: Option<Socket>,
    pub extra: Option<Socket>,
    pub room: RoomIdentity,
    pub stop_thread: Option<std::thread::JoinHandle<()>>,
    pub stop_done: Option<tokio::sync::oneshot::Receiver<std::result::Result<(), String>>>,
}

pub(super) fn settings() -> Value {
    json!({"name":"Held custom","seats":6,"smallBlind":"10","bigBlind":"20",
        "startingStack":"2400","minBuyIn":"1000","maxBuyIn":"10000",
        "timer":{"type":"seconds30"},"chipMode":{"type":"custom","startingInventory":[
            {"denomination":"1","count":0},{"denomination":"3","count":800}]},"visualsEnabled":true})
}

pub(super) async fn guest(auth: &crate::auth::AuthService) -> Result<SessionToken> {
    guest_at(auth, "127.0.0.1".parse()?).await
}

pub(super) async fn guest_at(
    auth: &crate::auth::AuthService,
    address: std::net::IpAddr,
) -> Result<SessionToken> {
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

impl Fixture {
    pub async fn new(probe: Arc<Probe>) -> Result<Self> {
        let disk = TemporaryDatabase::new()?;
        let database = Database::open(&disk.path()).await?;
        let policy = RequestPolicy::new("https://poker.example", TransportSecurity::Https)?;
        let (auth, auth_owner) =
            AuthRuntime::start(&database, policy.clone(), Arc::new(SystemClock)).await?;
        let token = guest(&auth).await?;
        let registry = RoomRegistry::new(database.clone(), auth.clone());
        let (service, owner) =
            RoomRuntime::with_settings_probe(registry.clone(), Arc::clone(&probe))?;
        let state = ApiState::new(registry.clone(), policy.clone());
        let app = api::router(state.clone())
            .merge(api::room_mutations::router(state, service.clone()))
            .merge(handler::router(WsState::with_rooms(
                service.clone(),
                policy,
            )));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?;
        let server = tokio::spawn(async move {
            axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await
        });
        let mut fixture = Self {
            service,
            registry,
            owner: Some(owner),
            probe,
            auth,
            auth_owner: Some(auth_owner),
            database,
            _disk: disk,
            server,
            address,
            token,
            socket: None,
            extra: None,
            room: RoomIdentity {
                room_id: crate::engine::ids::RoomId::from_uuid(uuid::Uuid::nil()),
                incarnation_id: uuid::Uuid::nil(),
            },
            stop_thread: None,
            stop_done: None,
        };
        fixture.room = fixture.create().await?;
        fixture.socket = Some(fixture.connect().await?);
        Ok(fixture)
    }

    pub async fn create(&self) -> Result<RoomIdentity> {
        let mut initial = settings();
        *initial.get_mut("chipMode").ok_or("chip mode")? = json!({"type":"numeric"});
        *initial.get_mut("visualsEnabled").ok_or("visuals")? = json!(false);
        let body = json!({"type":"create_room","protocolVersion":1,
            "commandId":"00000000-0000-0000-0000-000000000019","settings":initial,"password":null})
        .to_string();
        let request = format!(
            "POST /api/v1/rooms HTTP/1.1\r\nHost: {}\r\nOrigin: https://poker.example\r\nContent-Type: application/json\r\nCookie: __Host-openholdem={}\r\nX-CSRF-Token: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            self.address,
            self.token.expose(),
            self.token.csrf().expose(),
            body.len()
        );
        let mut stream = tokio::net::TcpStream::connect(self.address).await?;
        stream.write_all(request.as_bytes()).await?;
        let mut bytes = Vec::new();
        stream.take(262_144).read_to_end(&mut bytes).await?;
        let reply = String::from_utf8(bytes)?;
        let (headers, body) = reply.split_once("\r\n\r\n").ok_or("HTTP headers")?;
        assert!(headers.starts_with("HTTP/1.1 200"), "{reply}");
        match serde_json::from_str(body)? {
            RestResponse::JoinedRoom {
                room_id,
                incarnation_id,
                ..
            } => Ok(RoomIdentity {
                room_id: room_id.0,
                incarnation_id: incarnation_id.0,
            }),
            other => Err(format!("creation: {other:?}").into()),
        }
    }

    pub async fn connect(&self) -> Result<Socket> {
        self.connect_as(&self.token).await
    }

    pub async fn connect_as(&self, token: &SessionToken) -> Result<Socket> {
        let mut request = format!("ws://{}/ws", self.address).into_client_request()?;
        request
            .headers_mut()
            .insert("origin", "https://poker.example".parse()?);
        request
            .headers_mut()
            .insert("sec-websocket-protocol", "openholdem.v1".parse()?);
        request.headers_mut().insert(
            "cookie",
            format!("__Host-openholdem={}", token.expose()).parse()?,
        );
        let (mut socket, _) = tokio_tungstenite::connect_async(request).await?;
        socket
            .send(Message::Text(
                json!({"type":"hello","protocolVersion":1,
            "commandId":"00000000-0000-0000-0000-000000000001","csrfToken":token.csrf().expose()})
                .to_string()
                .into(),
            ))
            .await?;
        assert!(matches!(
            receive(&mut socket).await?,
            ServerMessage::Welcome { .. }
        ));
        Ok(socket)
    }

    pub async fn command(&mut self, kind: &str, id: u128) -> Result {
        let mut message = json!({"type":kind,"protocolVersion":1,"commandId":uuid::Uuid::from_u128(id).to_string(),
            "roomId":self.room.room_id.to_string(),"incarnationId":self.room.incarnation_id.to_string()});
        if kind == "update_settings" {
            message
                .as_object_mut()
                .ok_or("command object")?
                .insert("settings".to_owned(), settings());
        }
        self.socket
            .as_mut()
            .ok_or("socket")?
            .send(Message::Text(message.to_string().into()))
            .await?;
        Ok(())
    }

    pub async fn receive(&mut self) -> Result<ServerMessage> {
        receive(self.socket.as_mut().ok_or("socket")?).await
    }

    pub async fn entered(&self) -> Result {
        tokio::time::timeout(BOUND, self.probe.entered()).await?;
        Ok(())
    }
}

pub(super) async fn receive(socket: &mut Socket) -> Result<ServerMessage> {
    tokio::time::timeout(BOUND, async {
        loop {
            match socket.next().await.ok_or("socket closed")?? {
                Message::Text(text) => return Ok(serde_json::from_str(&text)?),
                Message::Ping(bytes) => socket.send(Message::Pong(bytes)).await?,
                other => return Err(format!("expected text: {other:?}").into()),
            }
        }
    })
    .await?
}
