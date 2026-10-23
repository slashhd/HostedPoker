use super::http::{Http, Result};
use futures_util::{SinkExt, StreamExt};
use openholdem_backend::{
    auth::SessionToken,
    protocol::{
        dto::{scalars::Revision, views::LobbySnapshot},
        events::{CommandStatus, ServerMessage},
    },
};
use std::time::Duration;
use tokio::{net::TcpStream, time::timeout};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream,
    tungstenite::{Message, client::IntoClientRequest},
};

pub type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

pub fn command(id: u32) -> String {
    format!("00000000-0000-0000-0000-{id:012}")
}

pub async fn connect(http: &Http, token: &SessionToken) -> Result<Socket> {
    let mut request = format!("ws://{}/ws", http.address).into_client_request()?;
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
    Ok(tokio_tungstenite::connect_async(request).await?.0)
}

pub async fn hello(socket: &mut Socket, token: &SessionToken) -> Result<()> {
    socket.send(Message::Text(serde_json::json!({"type":"hello","protocolVersion":1,"commandId":command(0),"csrfToken":token.csrf().expose()}).to_string().into())).await?;
    assert!(matches!(
        receive(socket).await?,
        ServerMessage::Welcome { .. }
    ));
    Ok(())
}

pub async fn subscribe(socket: &mut Socket, id: u32) -> Result<()> {
    socket.send(Message::Text(serde_json::json!({"type":"subscribe_lobby","protocolVersion":1,"commandId":command(id)}).to_string().into())).await?;
    Ok(())
}

pub async fn receive(socket: &mut Socket) -> Result<ServerMessage> {
    loop {
        match timeout(Duration::from_secs(7), socket.next())
            .await?
            .ok_or("closed socket")??
        {
            Message::Text(text) => {
                assert!(text.len() <= 65_536);
                for secret in [
                    "$argon2",
                    "protected password",
                    "ownCards",
                    "recipient",
                    "deck",
                    "password",
                ] {
                    assert!(!text.contains(secret), "private lobby field: {secret}");
                }
                return Ok(serde_json::from_str(text.as_str())?);
            }
            Message::Ping(bytes) => socket.send(Message::Pong(bytes)).await?,
            other => return Err(format!("unexpected frame {other:?}").into()),
        }
    }
}

pub async fn snapshot(socket: &mut Socket, initial: bool) -> Result<LobbySnapshot> {
    let mut rooms = Vec::new();
    let mut revision = None;
    let mut count = None;
    let mut total = None;
    for index in 0..128 {
        let part = match receive(socket).await? {
            ServerMessage::LobbySnapshot { part, .. } if initial => part,
            ServerMessage::LobbyUpdated { part, .. } if !initial => part,
            other => return Err(format!("expected lobby part, got {other:?}").into()),
        };
        assert_eq!(u32::from(part.part_index), index);
        assert_eq!(*revision.get_or_insert(part.revision), part.revision);
        assert_eq!(*count.get_or_insert(part.part_count), part.part_count);
        assert_eq!(*total.get_or_insert(part.total_rooms), part.total_rooms);
        rooms.extend(part.rooms);
        if index + 1 == u32::from(part.part_count) {
            assert_eq!(rooms.len(), usize::try_from(u32::from(part.total_rooms))?);
            return Ok(LobbySnapshot {
                revision: part.revision,
                rooms,
            });
        }
    }
    Err("incomplete lobby".into())
}

pub async fn ack(socket: &mut Socket, id: u32, revision: Revision) -> Result<()> {
    match receive(socket).await? {
        ServerMessage::CommandResult {
            command_id,
            revision: actual,
            status,
            ..
        } => {
            assert_eq!(command_id.0.to_string(), command(id));
            assert_eq!(actual, revision);
            assert_eq!(status, CommandStatus::Accepted {});
            Ok(())
        }
        other => Err(format!("expected ack, got {other:?}").into()),
    }
}

pub fn creation(name: &str) -> serde_json::Value {
    serde_json::json!({"type":"create_room","protocolVersion":1,"commandId":command(1),"password":null,
        "settings":{"name":name,"seats":6,"smallBlind":"10","bigBlind":"20","startingStack":"2000","minBuyIn":"1000","maxBuyIn":"10000","timer":{"type":"seconds30"},"chipMode":{"type":"automatic"},"visualsEnabled":true}})
}
