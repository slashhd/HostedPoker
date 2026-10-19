use super::{COMMAND, Result, RoomIdentity, SessionToken, Socket, TestResult};
use futures_util::{SinkExt, StreamExt};
use openholdem_backend::protocol::{dto::views::RoomSnapshot, events::ServerMessage};
use serde_json::json;
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message;

pub async fn receive(socket: &mut Socket) -> Result<ServerMessage> {
    loop {
        match tokio::time::timeout(Duration::from_secs(5), socket.next())
            .await?
            .ok_or("socket closed")??
        {
            Message::Text(text) => return Ok(serde_json::from_str(text.as_str())?),
            Message::Ping(bytes) => socket.send(Message::Pong(bytes)).await?,
            _ => return Err("unexpected socket frame".into()),
        }
    }
}

pub async fn hello(socket: &mut Socket, token: &SessionToken) -> TestResult {
    socket.send(Message::Text(json!({"type":"hello","protocolVersion":1,"commandId":COMMAND,"csrfToken":token.csrf().expose()}).to_string().into())).await?;
    assert!(matches!(
        receive(socket).await?,
        ServerMessage::Welcome { .. }
    ));
    Ok(())
}

pub async fn subscribe(socket: &mut Socket, room: RoomIdentity) -> Result<RoomSnapshot> {
    socket
        .send(Message::Text(
            json!({"type":"subscribe_room","protocolVersion":1,"commandId":COMMAND,
        "roomId":room.room_id.to_string(),"incarnationId":room.incarnation_id.to_string()})
            .to_string()
            .into(),
        ))
        .await?;
    let ServerMessage::RoomSnapshot { snapshot, .. } = receive(socket).await? else {
        return Err("snapshot missing".into());
    };
    assert!(matches!(
        receive(socket).await?,
        ServerMessage::CommandResult { .. }
    ));
    Ok(snapshot)
}

pub async fn update(socket: &mut Socket) -> Result<RoomSnapshot> {
    let ServerMessage::RoomUpdated { snapshot, .. } = receive(socket).await? else {
        return Err("update missing".into());
    };
    Ok(snapshot)
}

pub async fn action(socket: &mut Socket, view: &RoomSnapshot, kind: &str) -> TestResult {
    let action = if kind == "call" || kind == "all_in" {
        json!({"type":kind,"paymentSelection":null})
    } else {
        json!({"type":kind})
    };
    socket
        .send(Message::Text(
            json!({"type":"player_action","protocolVersion":1,"commandId":COMMAND,
        "roomId":view.room_id,"incarnationId":view.incarnation_id,"revision":view.revision,
        "handId":view.hand_id,"turnId":view.turn.as_ref().ok_or("turn")?.turn_id,"action":action})
            .to_string()
            .into(),
        ))
        .await?;
    Ok(())
}

pub async fn closed(socket: &mut Socket) -> TestResult {
    let frame = tokio::time::timeout(Duration::from_secs(7), socket.next()).await?;
    assert!(matches!(frame, None | Some(Err(_) | Ok(Message::Close(_)))));
    Ok(())
}
