use super::{
    http::{Http, Result},
    rooms, wire,
};
use futures_util::{SinkExt, StreamExt};
use openholdem_backend::protocol::{
    dto::views::Phase,
    events::{ChangeKind, CommandStatus, ServerMessage},
};
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message;

#[tokio::test]
async fn one_socket_keeps_room_start_before_its_ack_while_receiving_live_lobby_updates()
-> Result<()> {
    let mut http = Http::new().await?;
    let owner = http.fixture.guest().await?;
    let guest = http.fixture.guest().await?;
    let created = http
        .rooms
        .create(
            http.fixture.context(&owner),
            rooms::creation("Shared FIFO", 6)?,
        )
        .await?;
    let room = created.admission.handle.identity();
    http.rooms
        .join(http.fixture.context(&guest), rooms::join(room))
        .await?;
    let mut socket = wire::connect(&http, &owner).await?;
    wire::hello(&mut socket, &owner).await?;
    wire::subscribe(&mut socket, 1).await?;
    let initial = wire::snapshot(&mut socket, true).await?;
    wire::ack(&mut socket, 1, initial.revision).await?;
    socket.send(Message::Text(serde_json::json!({"type":"subscribe_room","protocolVersion":1,"commandId":wire::command(2),"roomId":room.room_id.to_string(),"incarnationId":room.incarnation_id.to_string()}).to_string().into())).await?;
    assert!(matches!(
        receive(&mut socket).await?,
        ServerMessage::RoomSnapshot { .. }
    ));
    assert!(
        matches!(receive(&mut socket).await?, ServerMessage::CommandResult { command_id, status: CommandStatus::Accepted {}, .. } if command_id.0.to_string() == wire::command(2))
    );
    socket.send(Message::Text(serde_json::json!({"type":"start","protocolVersion":1,"commandId":wire::command(3),"roomId":room.room_id.to_string(),"incarnationId":room.incarnation_id.to_string()}).to_string().into())).await?;
    let mut started = None;
    let mut acknowledged = false;
    let mut updated = false;
    for _ in 0..3 {
        match receive(&mut socket).await? {
            ServerMessage::RoomUpdated {
                change_kind: ChangeKind::HandStarted,
                snapshot,
                ..
            } => {
                assert!(started.replace(snapshot.revision).is_none());
            }
            ServerMessage::CommandResult {
                command_id,
                revision,
                status,
                ..
            } => {
                assert_eq!(command_id.0.to_string(), wire::command(3));
                assert_eq!(status, CommandStatus::Accepted {});
                assert_eq!(
                    Some(revision),
                    started,
                    "critical room start must precede its acknowledgement"
                );
                assert!(!acknowledged);
                acknowledged = true;
            }
            ServerMessage::LobbyUpdated { part, .. } => {
                assert!(!updated);
                assert_eq!(u32::from(part.part_count), 1);
                assert_eq!(u32::from(part.total_rooms), 1);
                let summary = part.rooms.first().ok_or("public room")?;
                assert_eq!(summary.phase, Phase::Preflop {});
                assert_eq!(u32::from(summary.occupied_seats), 2);
                updated = true;
            }
            other => return Err(format!("unexpected shared-queue event {other:?}").into()),
        }
    }
    assert!(started.is_some() && acknowledged && updated);
    socket.close(None).await?;
    http.close().await
}

async fn receive(socket: &mut wire::Socket) -> Result<ServerMessage> {
    let frame = tokio::time::timeout(Duration::from_secs(7), socket.next())
        .await?
        .ok_or("closed socket")??;
    let Message::Text(text) = frame else {
        return Err("expected room/lobby text event".into());
    };
    assert!(text.len() <= 65_536);
    Ok(serde_json::from_str(&text)?)
}
