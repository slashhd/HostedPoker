use futures_util::SinkExt;
use openholdem_backend::{
    protocol::events::{CommandStatus, ServerMessage},
    ws::RoomIdentity,
};
use serde_json::json;
use tokio_tungstenite::tungstenite::Message;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
use crate::socket;

pub fn require(condition: bool, message: &'static str) -> Result {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

pub async fn command(socket: &mut socket::Socket, room: RoomIdentity, kind: &str) -> Result {
    socket
        .send(Message::Text(
            json!({"type":kind,"protocolVersion":1,
                "commandId":"00000000-0000-0000-0000-000000000002",
                "roomId":room.room_id.to_string(),"incarnationId":room.incarnation_id.to_string()
            })
            .to_string()
            .into(),
        ))
        .await?;
    Ok(())
}

pub async fn accepted(
    socket: &mut socket::Socket,
) -> Result<openholdem_backend::engine::money::Revision> {
    match socket::receive(socket).await? {
        ServerMessage::CommandResult {
            status: CommandStatus::Accepted {},
            revision,
            ..
        } => Ok(revision.0),
        other => Err(format!("expected accepted command, received {other:?}").into()),
    }
}

pub async fn subscribe(socket: &mut socket::Socket, room: RoomIdentity) -> Result {
    command(socket, room, "subscribe_room").await?;
    require(
        matches!(
            socket::receive(socket).await?,
            ServerMessage::RoomSnapshot { .. }
        ),
        "room snapshot",
    )?;
    accepted(socket).await?;
    Ok(())
}
