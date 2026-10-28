use super::Result;
use crate::{
    http::Http,
    socket,
    support::Table,
    wire::{self, require},
};
use openholdem_backend::{
    protocol::{
        dto::{
            lobby::LobbyPart,
            views::{Phase, RoomSnapshot, SettlementStatus},
        },
        events::{ChangeKind, ServerMessage},
    },
    ws::{RoomIdentity, nlhe::NlheAdapter},
};

pub async fn update(socket: &mut socket::Socket, kind: ChangeKind) -> Result<RoomSnapshot> {
    match socket::receive(socket).await? {
        ServerMessage::RoomUpdated {
            change_kind,
            snapshot,
            ..
        } if change_kind == kind => Ok(snapshot),
        other => Err(format!("expected {kind:?}, received {other:?}").into()),
    }
}

pub async fn fresh(socket: &mut socket::Socket, room: RoomIdentity) -> Result<RoomSnapshot> {
    wire::command(socket, room, "request_snapshot").await?;
    let ServerMessage::RoomSnapshot { snapshot, .. } = socket::receive(socket).await? else {
        return Err(
            "fresh snapshot must precede its ACK, without terminal or implicit update".into(),
        );
    };
    require(
        wire::accepted(socket).await? == snapshot.revision.0,
        "fresh ACK revision",
    )?;
    Ok(snapshot)
}

pub fn preserved(before: &RoomSnapshot, after: &RoomSnapshot) -> Result {
    let mut normalized = after.clone();
    normalized.revision = before.revision;
    normalized.server_time = before.server_time;
    normalized.phase = before.phase.clone();
    normalized.settlement = before.settlement.clone();
    require(
        normalized == *before,
        "exact pending seats/inventory/commitments/pots/recipient/reveals/result/movements preserved",
    )
}

pub fn status(snapshot: &RoomSnapshot, failed: bool) -> Result {
    let hand_id = snapshot.hand_id.ok_or("current hand")?;
    let expected = if failed {
        SettlementStatus::Failed { hand_id }
    } else {
        SettlementStatus::Pending { hand_id }
    };
    let phase = if failed {
        Phase::PersistenceFailed {}
    } else {
        Phase::Settling {}
    };
    require(
        snapshot.phase == phase
            && snapshot.settlement == expected
            && snapshot.turn.is_none()
            && snapshot.recipient.legal_actions.is_empty(),
        "paired current-hand phase/status; no turn or actionable award",
    )?;
    if let Some(previous) = &snapshot.last_result {
        require(
            previous.hand_id != hand_id,
            "failed hand is current, not prior result",
        )?;
    }
    privacy(snapshot)
}

pub async fn coherent(http: &Http, table: &Table, view: &RoomSnapshot) -> Result {
    let native = table
        .handle
        .snapshot::<NlheAdapter>(table.member(0)?)
        .await?;
    require(
        native.phase == view.phase
            && native.revision == view.revision.0
            && native.settling
            && native.turn.is_none(),
        "native pending and wire phase agree at event barrier",
    )?;
    let (status, raw) = http.get(Some(table.token(0)?), "/api/v1/rooms").await?;
    let listing = crate::http::snapshot(status, serde_json::from_str(&raw)?)?;
    let summary = listing.rooms.first().ok_or("HTTP room summary")?;
    require(
        listing.rooms.len() == 1
            && summary.room_id == view.room_id
            && summary.incarnation_id == view.incarnation_id
            && summary.phase == view.phase
            && u32::from(summary.occupied_seats) == 2,
        "authenticated HTTP lobby agrees at stable phase",
    )
}

pub fn lobby(part: &LobbyPart, view: &RoomSnapshot) -> Result {
    let summary = part.rooms.first().ok_or("live lobby room")?;
    require(
        u32::from(part.part_index) == 0
            && u32::from(part.part_count) == 1
            && u32::from(part.total_rooms) == 1
            && part.rooms.len() == 1
            && summary.room_id == view.room_id
            && summary.incarnation_id == view.incarnation_id
            && summary.phase == view.phase
            && u32::from(summary.occupied_seats) == 2,
        "complete live lobby phase agrees with authenticated room projection",
    )
}

pub async fn lobby_update(socket: &mut socket::Socket, view: &RoomSnapshot) -> Result {
    let ServerMessage::LobbyUpdated { part, .. } = socket::receive(socket).await? else {
        return Err("expected unsolicited live lobby phase change".into());
    };
    lobby(&part, view)
}

fn privacy(snapshot: &RoomSnapshot) -> Result {
    let encoded = serde_json::to_value(snapshot)?;
    let object = encoded.as_object().ok_or("snapshot object")?;
    for forbidden in [
        "outcome",
        "pendingOutcome",
        "canonicalPayload",
        "payloadHash",
        "userId",
        "participants",
    ] {
        require(
            !object.contains_key(forbidden),
            "no frozen accounting or user mapping on wire",
        )?;
    }
    for seat in &snapshot.seats {
        let value = serde_json::to_value(seat)?;
        let fields = value.as_object().ok_or("seat object")?;
        require(
            !fields.contains_key("cards")
                && !fields.contains_key("ownCards")
                && !fields.contains_key("userId"),
            "private cards and account mappings absent from public seats",
        )?;
    }
    Ok(())
}
