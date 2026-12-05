use super::{
    settings_wire_fixture::{BOUND, Fixture, Result, Socket, guest, receive},
    settings_wire_races::accepted,
};
use crate::{
    auth::SessionToken,
    engine::{nlhe::betting::Action, outcome::PayloadHash},
    protocol::{
        dto::{
            rest::RestResponse,
            views::{RoomSnapshot, SeatStatus},
        },
        errors::ProtocolError,
        events::{CommandStatus, ServerMessage},
    },
    ws::{
        RoomHandle, RoomIdentity,
        commands::ActionContext,
        nlhe::{NlheAction, NlheAdapter},
    },
};
use futures_util::SinkExt;
use serde_json::json;
use std::sync::atomic::Ordering;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_tungstenite::tungstenite::Message;

pub(super) async fn deferred_close(fixture: &mut Fixture) -> Result {
    fixture.command("update_settings", 20).await?;
    fixture.entered().await?;
    let second = guest(&fixture.auth).await?;
    let second = join(fixture, &second).await?;
    fixture.command("start", 21).await?;
    accepted(fixture.receive().await?, 21, 2);
    let third_token = guest(&fixture.auth).await?;
    let third = join(fixture, &third_token).await?;
    fixture.extra = Some(fixture.connect_as(&third_token).await?);
    let room = fixture.room;
    let before = snapshot(fixture.extra.as_mut().ok_or("third socket")?, room, 30).await?;
    accepted(
        receive(fixture.extra.as_mut().ok_or("third socket")?).await?,
        30,
        3,
    );
    let third_player = third.seat()?.player_id;
    let before_seat = before
        .seats
        .iter()
        .find(|seat| seat.player_id.0 == third_player)
        .ok_or("third seat")?;
    assert_eq!(before_seat.status, SeatStatus::Waiting {});
    assert_eq!(before.recipient.own_cards, []);

    fixture.command("close", 22).await?;
    accepted(fixture.receive().await?, 22, 4);
    unavailable(&fixture.receive().await?, 20, room);
    assert!(!fixture.probe.released.load(Ordering::Acquire));

    let socket = fixture.extra.as_mut().ok_or("third socket")?;
    send(socket, room, ("set_sit_out", 31)).await?;
    unavailable(&receive(socket).await?, 31, room);
    let after = snapshot(socket, room, 32).await?;
    accepted(receive(socket).await?, 32, 4);
    assert_eq!(after.revision.0.value(), 4);
    assert_eq!(
        after
            .seats
            .iter()
            .find(|seat| seat.player_id.0 == third_player),
        Some(before_seat)
    );
    assert_eq!(after.recipient.own_cards, []);
    assert_eq!(
        after.turn.map(|turn| (turn.turn_id, turn.player_id)),
        before.turn.map(|turn| (turn.turn_id, turn.player_id))
    );
    fixture.command("request_snapshot", 23).await?;
    assert!(
        matches!(fixture.receive().await?, ServerMessage::RoomSnapshot { snapshot, .. }
        if snapshot.revision.0.value() == 4 && snapshot.turn.is_some())
    );
    accepted(fixture.receive().await?, 23, 4);

    settle_hand(fixture, &second).await?;
    assert!(
        matches!(fixture.receive().await?, ServerMessage::RoomClosed { room_id, incarnation_id, revision, .. }
        if room_id.0 == room.room_id && incarnation_id.0 == room.incarnation_id && revision.0.value() == 6)
    );
    assert!(!fixture.probe.released.load(Ordering::Acquire));
    fixture.probe.release();
    tokio::time::timeout(BOUND, fixture.probe.finished()).await?;
    Ok(())
}

async fn settle_hand(fixture: &mut Fixture, second: &RoomHandle) -> Result {
    let admin = fixture.registry.member(
        &fixture.auth.authenticate(fixture.token.clone()).await?,
        fixture.room,
    )?;
    let actor = fixture
        .owner
        .as_ref()
        .ok_or("owner")?
        .lock()?
        .entries
        .first()
        .ok_or("entry")?
        .actor
        .clone();
    let live = actor.snapshot::<NlheAdapter>(&admin).await?;
    let turn = live.turn.ok_or("live turn")?;
    let acting_member = [&admin, second]
        .into_iter()
        .find(|member| {
            member
                .seat()
                .is_ok_and(|seat| seat.player_id == turn.player)
        })
        .ok_or("current player")?;
    let action_revision = actor
        .action::<NlheAdapter>(
            acting_member,
            (
                ActionContext {
                    room: live.room,
                    revision: live.revision,
                    hand: turn.hand,
                    turn: turn.id,
                },
                NlheAction {
                    action: Action::Fold,
                    selection: None,
                },
            ),
        )
        .await?;
    assert_eq!(action_revision.value(), 5);
    let pending = actor.snapshot::<NlheAdapter>(&admin).await?;
    assert!(pending.settling && pending.turn.is_none() && pending.view.last_result.is_none());
    let request = fixture
        .owner
        .as_mut()
        .ok_or("owner")?
        .try_settlement()?
        .ok_or("exact settlement request")?;
    let outcome = request.outcome();
    assert_eq!(outcome.identity().hand_id(), turn.hand);
    assert_eq!(
        outcome.identity().payload_hash(),
        PayloadHash::sha256(outcome.canonical_payload())
    );
    let mut participants = outcome
        .start()
        .participants()
        .iter()
        .map(|participant| participant.player_id())
        .collect::<Vec<_>>();
    participants.sort_unstable();
    let mut dealt = vec![admin.seat()?.player_id, second.seat()?.player_id];
    dealt.sort_unstable();
    assert_eq!(participants, dealt);
    assert_eq!(
        outcome
            .results()
            .iter()
            .map(|result| result.end_stack().value())
            .sum::<u64>(),
        4800
    );
    let identity = outcome.identity();
    println!("non-durable fixture acknowledgement of exact settlement {identity:?}");
    assert!(request.acknowledge(identity));
    Ok(())
}

fn unavailable(message: &ServerMessage, id: u128, room: RoomIdentity) {
    assert!(
        matches!(message, ServerMessage::CommandResult { command_id, revision,
        status: CommandStatus::Rejected { error: ProtocolError::RoomUnavailable {} }, .. }
        if *command_id.0.as_uuid() == uuid::Uuid::from_u128(id) && revision.0.value() == 4),
        "room {room:?}: {message:?}"
    );
}

async fn send(socket: &mut Socket, room: RoomIdentity, command: (&str, u128)) -> Result {
    let (kind, id) = command;
    let mut message = json!({"type":kind,"protocolVersion":1,
        "commandId":uuid::Uuid::from_u128(id).to_string(),"roomId":room.room_id.to_string(),
        "incarnationId":room.incarnation_id.to_string()});
    if kind == "set_sit_out" {
        message
            .as_object_mut()
            .ok_or("command object")?
            .insert("sitOut".to_owned(), json!(true));
    }
    socket
        .send(Message::Text(message.to_string().into()))
        .await?;
    Ok(())
}

async fn snapshot(socket: &mut Socket, room: RoomIdentity, id: u128) -> Result<RoomSnapshot> {
    send(socket, room, ("request_snapshot", id)).await?;
    match receive(socket).await? {
        ServerMessage::RoomSnapshot { snapshot, .. } => Ok(snapshot),
        other => Err(format!("snapshot: {other:?}").into()),
    }
}

async fn join(fixture: &Fixture, token: &SessionToken) -> Result<RoomHandle> {
    let room = fixture.room;
    let body = json!({"type":"join_room","protocolVersion":1,
        "commandId":uuid::Uuid::from_u128(10).to_string(),"roomId":room.room_id.to_string(),
        "password":null,"buyIn":"2400"})
    .to_string();
    let request = format!(
        "POST /api/v1/rooms/{}/join HTTP/1.1\r\nHost: {}\r\nOrigin: https://poker.example\r\nContent-Type: application/json\r\nCookie: __Host-openholdem={}\r\nX-CSRF-Token: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        room.room_id,
        fixture.address,
        token.expose(),
        token.csrf().expose(),
        body.len()
    );
    let mut stream = tokio::net::TcpStream::connect(fixture.address).await?;
    stream.write_all(request.as_bytes()).await?;
    let mut bytes = Vec::new();
    stream.take(262_144).read_to_end(&mut bytes).await?;
    let reply = String::from_utf8(bytes)?;
    let (headers, body) = reply.split_once("\r\n\r\n").ok_or("HTTP headers")?;
    assert!(headers.starts_with("HTTP/1.1 200"), "{reply}");
    assert!(
        matches!(serde_json::from_str::<RestResponse>(body)?, RestResponse::JoinedRoom {
        room_id, incarnation_id, .. } if room_id.0 == room.room_id && incarnation_id.0 == room.incarnation_id)
    );
    Ok(fixture
        .registry
        .member(&fixture.auth.authenticate(token.clone()).await?, room)?)
}
