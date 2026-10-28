use futures_util::{SinkExt, StreamExt};
use openholdem_backend::{auth::SessionToken, protocol::events::ServerMessage};
use serde_json::json;
use std::{net::SocketAddr, time::Duration};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream,
    tungstenite::{Message, client::IntoClientRequest},
};

pub type Socket = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub async fn connect(address: SocketAddr, token: &SessionToken) -> Result<Socket> {
    let mut request = format!("ws://{address}/ws").into_client_request()?;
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
    socket.send(Message::Text(json!({"type":"hello","protocolVersion":1,"commandId":"00000000-0000-0000-0000-000000000001","csrfToken":token.csrf().expose()}).to_string().into())).await?;
    assert!(matches!(
        receive(&mut socket).await?,
        ServerMessage::Welcome { .. }
    ));
    Ok(socket)
}

pub async fn receive(socket: &mut Socket) -> Result<ServerMessage> {
    let frame = tokio::time::timeout(Duration::from_secs(5), socket.next())
        .await?
        .ok_or("socket closed")??;
    let Message::Text(text) = frame else {
        return Err("expected text".into());
    };
    Ok(serde_json::from_str(&text)?)
}
