use crate::{http::Http, rooms, socket};
use futures_util::SinkExt;
use openholdem_backend::{
    auth::SessionToken,
    protocol::{dto::rest::RestResponse, events::ServerMessage},
    ws::RoomIdentity,
};
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::Message;

pub struct Fixture {
    pub service: openholdem_backend::ws::runtime::RoomService,
    pub http: Http,
    pub token: SessionToken,
    pub socket: Option<socket::Socket>,
}

pub fn settings() -> Value {
    json!({"name":"Wire replacement","seats":6,"smallBlind":"10","bigBlind":"20",
        "startingStack":"4000","minBuyIn":"1000","maxBuyIn":"10000",
        "timer":{"type":"seconds30"},"chipMode":{"type":"numeric"},"visualsEnabled":false})
}

pub fn set(candidate: &mut Value, field: &str, value: Value) -> rooms::TestResult {
    candidate
        .as_object_mut()
        .ok_or("settings object")?
        .insert(field.to_owned(), value);
    Ok(())
}

pub fn envelope(room: RoomIdentity, candidate: &Value) -> Value {
    json!({"type":"update_settings","protocolVersion":1,
        "commandId":"00000000-0000-0000-0000-000000000020",
        "roomId":room.room_id.to_string(),"incarnationId":room.incarnation_id.to_string(),
        "settings":candidate})
}

impl Fixture {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let mut fixture = rooms::Fixture::new().await?;
        let token = fixture.guest().await?;
        let (http, service) = Http::start(fixture).await?;
        Ok(Self {
            http,
            service,
            token,
            socket: None,
        })
    }

    pub async fn create(&self) -> Result<RoomIdentity, Box<dyn std::error::Error>> {
        let mut initial = settings();
        set(&mut initial, "name", json!("Wire before"))?;
        set(&mut initial, "startingStack", json!("2000"))?;
        let body = json!({"type":"create_room","protocolVersion":1,
            "commandId":"00000000-0000-0000-0000-000000000019",
            "settings":initial,"password":null})
        .to_string();
        let (status, reply) = self.http.request(&format!(
            "POST /api/v1/rooms HTTP/1.1\r\nHost: {}\r\nOrigin: https://poker.example\r\nContent-Type: application/json\r\nCookie: __Host-openholdem={}\r\nX-CSRF-Token: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            self.http.address, self.token.expose(), self.token.csrf().expose(), body.len()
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
            other => Err(format!("expected joined room: {other:?}").into()),
        }
    }

    pub async fn update(&mut self, room: RoomIdentity, candidate: Value) -> rooms::TestResult {
        let socket = self.socket.as_mut().ok_or("socket missing")?;
        socket
            .send(Message::Text(envelope(room, &candidate).to_string().into()))
            .await?;
        Ok(())
    }

    pub async fn receive(&mut self) -> Result<ServerMessage, Box<dyn std::error::Error>> {
        socket::receive(self.socket.as_mut().ok_or("socket missing")?).await
    }

    pub async fn snapshot(
        &mut self,
        room: RoomIdentity,
    ) -> Result<openholdem_backend::protocol::dto::views::RoomSnapshot, Box<dyn std::error::Error>>
    {
        self.socket
            .as_mut()
            .ok_or("socket")?
            .send(Message::Text(
                json!({"type":"request_snapshot","protocolVersion":1,
            "commandId":"00000000-0000-0000-0000-000000000021",
            "roomId":room.room_id.to_string(),"incarnationId":room.incarnation_id.to_string()})
                .to_string()
                .into(),
            ))
            .await?;
        let snapshot = match self.receive().await? {
            ServerMessage::RoomSnapshot { snapshot, .. } => snapshot,
            other => return Err(format!("snapshot: {other:?}").into()),
        };
        assert!(matches!(
            self.receive().await?,
            ServerMessage::CommandResult {
                status: openholdem_backend::protocol::events::CommandStatus::Accepted {},
                ..
            }
        ));
        Ok(snapshot)
    }

    pub async fn lobby(
        &self,
    ) -> Result<openholdem_backend::protocol::dto::views::LobbySnapshot, Box<dyn std::error::Error>>
    {
        let (status, body) = self.http.get(Some(&self.token), "/api/v1/rooms").await?;
        crate::http::snapshot(status, serde_json::from_str(&body)?)
    }

    pub async fn close(&mut self) -> rooms::TestResult {
        let closed = match self.socket.take() {
            Some(mut socket) => socket.close(None).await.map_err(|error| error.to_string()),
            None => Ok(()),
        };
        let shutdown = self.http.close().await;
        closed?;
        shutdown
    }
}
