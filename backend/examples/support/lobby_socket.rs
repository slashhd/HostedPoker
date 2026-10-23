use super::Result;
use futures_util::{SinkExt, StreamExt};
use openholdem_backend::{
    auth::SessionToken,
    protocol::events::{CommandStatus, ServerMessage},
};
use serde_json::json;
use std::{net::SocketAddr, time::Duration};
use tokio::net::TcpStream;
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream,
    tungstenite::{Message, client::IntoClientRequest},
};

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

pub async fn connect(address: SocketAddr, reader: &SessionToken) -> Result<Socket> {
    let mut request = format!("ws://{address}/ws").into_client_request()?;
    request
        .headers_mut()
        .insert("origin", "https://poker.example".parse()?);
    request
        .headers_mut()
        .insert("sec-websocket-protocol", "openholdem.v1".parse()?);
    request.headers_mut().insert(
        "cookie",
        format!("__Host-openholdem={}", reader.expose()).parse()?,
    );
    let (mut socket, _) = tokio_tungstenite::connect_async(request).await?;
    socket.send(Message::Text(json!({"type":"hello","protocolVersion":1,"commandId":"00000000-0000-0000-0000-000000000010","csrfToken":reader.csrf().expose()}).to_string().into())).await?;
    assert!(matches!(
        receive(&mut socket).await?,
        ServerMessage::Welcome { .. }
    ));
    socket.send(Message::Text(json!({"type":"subscribe_lobby","protocolVersion":1,"commandId":"00000000-0000-0000-0000-000000000011"}).to_string().into())).await?;
    let revision = match receive(&mut socket).await? {
        ServerMessage::LobbySnapshot { part, .. } => {
            assert_eq!(part.rooms.len(), 0);
            assert_eq!(u32::from(part.part_count), 1);
            part.revision
        }
        other => return Err(format!("expected initial snapshot, got {other:?}").into()),
    };
    assert!(
        matches!(receive(&mut socket).await?, ServerMessage::CommandResult { command_id, revision: actual, status: CommandStatus::Accepted {}, .. } if actual == revision && command_id.0.to_string() == "00000000-0000-0000-0000-000000000011")
    );
    Ok(socket)
}

async fn receive(socket: &mut Socket) -> Result<ServerMessage> {
    let frame = tokio::time::timeout(Duration::from_secs(7), socket.next())
        .await?
        .ok_or("closed WS")??;
    let Message::Text(text) = frame else {
        return Err("expected text frame".into());
    };
    assert!(text.len() <= 65_536);
    Ok(serde_json::from_str(&text)?)
}

pub async fn count(socket: &mut Socket, expected: u32) -> Result {
    match receive(socket).await? {
        ServerMessage::LobbyUpdated { part, .. } => {
            assert_eq!(u32::from(part.part_count), 1);
            assert_eq!(part.rooms.len(), 1);
            assert_eq!(
                u32::from(part.rooms.first().ok_or("live room")?.occupied_seats),
                expected
            );
        }
        other => return Err(format!("expected live update, got {other:?}").into()),
    }
    Ok(())
}
