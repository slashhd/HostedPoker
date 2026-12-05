use crate::{http::Http, rooms, socket};
use futures_util::{SinkExt, StreamExt};
use openholdem_backend::{
    auth::SessionToken,
    engine::money::Revision,
    protocol::{
        dto::{rest::RestResponse, views::RoomSnapshot},
        events::{CommandStatus, ServerMessage},
    },
    ws::RoomIdentity,
};
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::Message;

pub type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

pub struct Fixture {
    pub http: Http,
    pub tokens: Vec<SessionToken>,
    pub sockets: Vec<socket::Socket>,
    pub room: Option<RoomIdentity>,
    pub table: Option<crate::support::Table>,
    pub clock: std::sync::Arc<crate::AuthClock>,
    sequence: u128,
}

pub fn settings() -> Value {
    json!({"name":"Eligibility","seats":6,"smallBlind":"10","bigBlind":"20",
        "startingStack":"2000","minBuyIn":"1000","maxBuyIn":"10000",
        "timer":{"type":"seconds30"},"chipMode":{"type":"numeric"},"visualsEnabled":false})
}

impl Fixture {
    pub async fn new(expiring: bool) -> Result<Self> {
        let clock = std::sync::Arc::new(crate::AuthClock(std::sync::atomic::AtomicU64::new(
            1_000_000,
        )));
        let rooms = if expiring {
            rooms::Fixture::with_clock(clock.clone()).await?
        } else {
            rooms::Fixture::new().await?
        };
        let (http, _) = Http::start(rooms).await?;
        Ok(Self {
            http,
            tokens: Vec::new(),
            sockets: Vec::new(),
            room: None,
            table: None,
            clock,
            sequence: 100,
        })
    }

    pub fn identity(&self) -> Result<RoomIdentity> {
        self.room.ok_or_else(|| "room missing".into())
    }

    pub async fn setup_native(&mut self, count: usize) -> Result {
        self.table = Some(crate::support::Table::new(&mut self.http.fixture, count, count).await?);
        let table = self.table.as_ref().ok_or("table")?;
        self.room = Some(table.member(0)?.identity());
        self.tokens.clone_from(&table.tokens);
        for index in 0..count {
            self.sockets.push(
                socket::connect(self.http.address, self.tokens.get(index).ok_or("token")?).await?,
            );
            self.command(index, json!({"type":"subscribe_room"}))
                .await?;
        }
        Ok(())
    }

    pub async fn setup(&mut self, count: usize) -> Result {
        for _ in 0..count {
            self.tokens.push(self.http.fixture.guest().await?);
        }
        let body = json!({"type":"create_room","protocolVersion":1,
            "commandId":uuid::Uuid::from_u128(10).to_string(),"settings":settings(),"password":null});
        self.room = Some(self.post(0, ("/api/v1/rooms", body)).await?);
        let room = self.identity()?;
        for index in 1..count {
            let path = format!("/api/v1/rooms/{}/join", room.room_id);
            let body = json!({"type":"join_room","protocolVersion":1,
                "commandId":uuid::Uuid::from_u128(11).to_string(),"roomId":room.room_id.to_string(),
                "password":null,"buyIn":"2000"});
            assert_eq!(self.post(index, (&path, body)).await?, room);
        }
        for index in 0..count {
            self.sockets.push(
                socket::connect(self.http.address, self.tokens.get(index).ok_or("token")?).await?,
            );
            self.command(index, json!({"type":"subscribe_room"}))
                .await?;
        }
        Ok(())
    }

    async fn post(&self, index: usize, request: (&str, Value)) -> Result<RoomIdentity> {
        let token = self.tokens.get(index).ok_or("token")?;
        let (path, body) = request;
        let body = body.to_string();
        let (status, reply) = self.http.request(&format!(
            "POST {path} HTTP/1.1\r\nHost: {}\r\nOrigin: https://poker.example\r\nContent-Type: application/json\r\nCookie: __Host-openholdem={}\r\nX-CSRF-Token: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            self.http.address, token.expose(), token.csrf().expose(), body.len()
        )).await?;
        assert_eq!(status, 200, "{reply}");
        match serde_json::from_str(&reply)? {
            RestResponse::JoinedRoom {
                room_id,
                incarnation_id,
                ..
            } => Ok(RoomIdentity {
                room_id: room_id.0,
                incarnation_id: incarnation_id.0,
            }),
            other => Err(format!("HTTP admission: {other:?}").into()),
        }
    }

    pub async fn send(&mut self, index: usize, mut fields: Value) -> Result<uuid::Uuid> {
        let room = self.identity()?;
        self.sequence = self.sequence.checked_add(1).ok_or("sequence overflow")?;
        let id = uuid::Uuid::from_u128(self.sequence);
        let object = fields.as_object_mut().ok_or("command object")?;
        object.extend(
            json!({"protocolVersion":1,"commandId":id.to_string(),
            "roomId":room.room_id.to_string(),"incarnationId":room.incarnation_id.to_string()})
            .as_object()
            .ok_or("envelope")?
            .clone(),
        );
        let socket = self.sockets.get_mut(index).ok_or("socket")?;
        socket
            .send(Message::Text(fields.to_string().into()))
            .await?;
        Ok(id)
    }

    pub async fn command(
        &mut self,
        index: usize,
        fields: Value,
    ) -> Result<(Revision, Option<RoomSnapshot>)> {
        let id = self.send(index, fields).await?;
        let socket = self.sockets.get_mut(index).ok_or("socket")?;
        let mut snapshot = None;
        loop {
            match receive(socket).await? {
                ServerMessage::RoomUpdated { snapshot: view, .. }
                | ServerMessage::RoomSnapshot { snapshot: view, .. } => snapshot = Some(view),
                ServerMessage::CommandResult {
                    command_id,
                    revision,
                    status,
                    ..
                } => {
                    assert_eq!(*command_id.0.as_uuid(), id);
                    assert_eq!(status, CommandStatus::Accepted {});
                    println!("command {id}: Accepted revision {}", revision.0.value());
                    return Ok((revision.0, snapshot));
                }
                other => {
                    return Err(format!("expected correlated Accepted, received {other:?}").into());
                }
            }
        }
    }

    pub async fn snapshot(&mut self, index: usize) -> Result<RoomSnapshot> {
        self.command(index, json!({"type":"request_snapshot"}))
            .await?
            .1
            .ok_or_else(|| "snapshot missing".into())
    }

    pub async fn reconnect(&mut self, index: usize) -> Result {
        self.sockets
            .get_mut(index)
            .ok_or("socket")?
            .close(None)
            .await?;
        let replacement =
            socket::connect(self.http.address, self.tokens.get(index).ok_or("token")?).await?;
        *self.sockets.get_mut(index).ok_or("socket")? = replacement;
        self.command(index, json!({"type":"subscribe_room"}))
            .await?;
        Ok(())
    }

    pub async fn native(
        &self,
    ) -> Result<
        openholdem_backend::ws::commands::Snapshot<
            openholdem_backend::engine::nlhe::view::PlayerView,
        >,
    > {
        let table = self.table.as_ref().ok_or("table")?;
        Ok(table
            .handle
            .snapshot::<openholdem_backend::ws::nlhe::NlheAdapter>(table.member(0)?)
            .await?)
    }

    pub async fn receipt(
        &mut self,
    ) -> Result<openholdem_backend::ws::settlement_port::SettlementRequest> {
        Ok(tokio::time::timeout(
            std::time::Duration::from_secs(5),
            self.table.as_mut().ok_or("table")?.settlements.recv(),
        )
        .await?
        .ok_or("receipt")?)
    }

    pub async fn close(&mut self) -> Result {
        let mut errors = Vec::new();
        for socket in &mut self.sockets {
            match socket.close(None).await {
                Ok(())
                | Err(
                    tokio_tungstenite::tungstenite::Error::AlreadyClosed
                    | tokio_tungstenite::tungstenite::Error::ConnectionClosed,
                ) => {}
                Err(tokio_tungstenite::tungstenite::Error::Io(error))
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::ConnectionAborted
                            | std::io::ErrorKind::ConnectionReset
                            | std::io::ErrorKind::BrokenPipe
                    ) => {}
                Err(error) => errors.push(error.to_string()),
            }
        }
        self.sockets.clear();
        if let Some(table) = self.table.take()
            && let Err(error) = table.close().await
        {
            errors.push(error.to_string());
        }
        if let Err(error) = self.http.close().await {
            errors.push(error.to_string());
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("; ").into())
        }
    }
}

pub async fn receive(socket: &mut socket::Socket) -> Result<ServerMessage> {
    loop {
        let message = tokio::time::timeout(std::time::Duration::from_secs(5), socket.next())
            .await?
            .ok_or("socket closed")??;
        match message {
            Message::Text(text) => return Ok(serde_json::from_str(&text)?),
            Message::Ping(bytes) => socket.send(Message::Pong(bytes)).await?,
            Message::Pong(_) => {}
            other => return Err(format!("expected text: {other:?}").into()),
        }
    }
}
