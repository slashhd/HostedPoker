use super::Result;
use crate::{
    socket,
    wire::{self, require},
};
use openholdem_backend::{
    engine::money::Revision,
    protocol::{
        dto::views::RoomSnapshot,
        errors::ProtocolError,
        events::{ChangeKind, CommandStatus, ServerMessage},
    },
    ws::RoomIdentity,
};

pub async fn ack(
    socket: &mut socket::Socket,
    revision: Revision,
    error: Option<ProtocolError>,
) -> Result {
    let ServerMessage::CommandResult {
        command_id,
        revision: actual,
        status,
        ..
    } = socket::receive(socket).await?
    else {
        return Err("expected CommandResult, not codec Error or implicit subscription".into());
    };
    require(
        command_id.0.to_string() == "00000000-0000-0000-0000-000000000002" && actual.0 == revision,
        "exact commandId/revision",
    )?;
    match (status, error) {
        (CommandStatus::Accepted {}, None) => Ok(()),
        (CommandStatus::Rejected { error: actual }, Some(expected)) if actual == expected => Ok(()),
        other => Err(format!("unexpected command status: {other:?}").into()),
    }
}

pub async fn update(socket: &mut socket::Socket, expected: ChangeKind) -> Result<RoomSnapshot> {
    match socket::receive(socket).await? {
        ServerMessage::RoomUpdated {
            change_kind,
            snapshot,
            ..
        } if change_kind == expected => Ok(snapshot),
        other => Err(format!("expected {expected:?} publication, got {other:?}").into()),
    }
}

pub async fn fresh(socket: &mut socket::Socket, room: RoomIdentity) -> Result<RoomSnapshot> {
    wire::command(socket, room, "request_snapshot").await?;
    let ServerMessage::RoomSnapshot { snapshot, .. } = socket::receive(socket).await? else {
        return Err("snapshot must precede ACK with no implicit publication".into());
    };
    ack(socket, snapshot.revision.0, None).await?;
    Ok(snapshot)
}

pub fn preserved(before: &RoomSnapshot, after: &RoomSnapshot) -> Result {
    let mut normalized = after.clone();
    normalized.revision = before.revision;
    normalized.server_time = before.server_time;
    normalized.phase = before.phase.clone();
    normalized.settlement = before.settlement.clone();
    if let (Some(original), Some(current)) = (&before.turn, &mut normalized.turn) {
        require(
            current.turn_id == original.turn_id && current.player_id == original.player_id,
            "same wire action opportunity",
        )?;
        current.deadline = original.deadline;
    }
    require(
        normalized == *before,
        "all recipient/public data preserved except explicit phase/revision/status/time",
    )
}

pub async fn refill() {
    tokio::time::pause();
    tokio::time::advance(std::time::Duration::from_millis(1_200)).await;
    tokio::time::resume();
}
