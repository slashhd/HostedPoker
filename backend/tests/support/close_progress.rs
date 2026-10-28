use super::{
    http::Http,
    socket,
    support::Table,
    wire::{accepted, command, require},
};
use futures_util::SinkExt;
use openholdem_backend::{
    engine::{ids::CommandId, money::Revision},
    protocol::{
        dto::{
            ClientMessage, PlayerAction,
            counts::V1,
            views::{LegalAction, Phase, RoomSnapshot},
        },
        events::{ChangeKind, ServerMessage},
    },
    ws::RoomIdentity,
};
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

pub async fn exercise() -> Result {
    let mut http = Http::new().await?;
    let mut table = None;
    let mut sockets = Vec::new();
    let result = match tokio::time::timeout(
        Duration::from_secs(20),
        scenario(&mut http, &mut table, &mut sockets),
    )
    .await
    {
        Ok(result) => result.map_err(|error| error.to_string()),
        Err(error) => Err(error.to_string()),
    };
    let mut cleanup = Ok(());
    for socket in &mut sockets {
        match tokio::time::timeout(Duration::from_secs(5), socket.close(None)).await {
            Ok(Ok(())) => {}
            other => cleanup = Err(format!("socket teardown: {other:?}")),
        }
    }
    drop(sockets);
    if let Some(mut table) = table {
        if result.is_err() {
            table.task.abort();
        }
        let joined = match tokio::time::timeout(Duration::from_secs(5), &mut table.task).await {
            Ok(joined) => joined,
            Err(error) => {
                table.task.abort();
                cleanup = Err(error.to_string());
                table.task.await
            }
        };
        match joined {
            Ok(Ok(())) => {}
            Err(error) if error.is_cancelled() && result.is_err() => {}
            other => cleanup = Err(format!("actor teardown: {other:?}")),
        }
    }
    let shutdown = http.close().await.map_err(|error| error.to_string());
    drop(http);
    cleanup?;
    shutdown?;
    println!("two-principal progress teardown: sockets/server/actor/runtime/auth/database cleaned");
    result?;
    println!(
        "authenticated two-principal deferred Close: A ACK before intent update; B legal wire Fold accepted from delivered N+1 context; exact fixture receipt only; both HandCompleted before RoomClosed at same committed revision; membership gone before terminal; all owned resources cleaned; no DB durability claim"
    );
    Ok(())
}

async fn scenario(
    http: &mut Http,
    owned: &mut Option<Table>,
    sockets: &mut Vec<socket::Socket>,
) -> Result {
    *owned = Some(Table::new(&mut http.fixture, 2, 2).await?);
    let table = owned.as_mut().ok_or("table")?;
    let room = table.member(0)?.identity();
    let admin = table.player(0)?;
    let acting = table.player(1)?;
    require(admin != acting, "distinct authenticated principals")?;
    for token in &table.tokens {
        sockets.push(socket::connect(http.address, token).await?);
    }
    let (admins, actors) = sockets.split_at_mut(1);
    let requester = admins.first_mut().ok_or("admin socket")?;
    let actor = actors.first_mut().ok_or("acting socket")?;
    let admin_before = opening(table, requester).await?;
    let before = subscribe(actor, room).await?;
    let turn = before.turn.as_ref().ok_or("B turn")?;
    let legal = &before.recipient.legal_actions;
    require(
        (before.room_id.0, before.incarnation_id.0) == (room.room_id, room.incarnation_id)
            && (before.admin_id.0, before.recipient.player_id.0) == (admin, acting)
            && turn.player_id.0 == acting
            && before.phase == Phase::Preflop {}
            && legal.contains(&LegalAction::Fold {}),
        "B, not A, is current actor with legal Fold",
    )?;
    command(requester, room, "close").await?;
    let revision = accepted(requester).await?;
    require(revision == before.revision.0.checked_next()?, "close N+1")?;
    println!("A close ACK accepted at N+1; B waiting for unsolicited ordinary intent context");
    let delivered = update(actor, ChangeKind::StateChanged).await?;
    preserved(&before, &delivered, revision)?;
    let admin_delivered = update(requester, ChangeKind::StateChanged).await?;
    preserved(&admin_before, &admin_delivered, revision)?;
    action(actor, &delivered, PlayerAction::Fold {}).await?;
    let settling = update(actor, ChangeKind::StateChanged).await?;
    require(
        accepted(actor).await? == settling.revision.0,
        "B Fold accepted",
    )?;
    let admin_settling = update(requester, ChangeKind::StateChanged).await?;
    require(
        settling.phase == Phase::Settling {}
            && admin_settling.phase == Phase::Settling {}
            && settling.revision.0 == revision.checked_next()?
            && admin_settling.revision == settling.revision
            && settling.last_result.is_none(),
        "legal Fold settles without premature completion",
    )?;
    complete(table, [requester, actor], &settling).await
}

async fn opening(table: &Table, requester: &mut socket::Socket) -> Result<RoomSnapshot> {
    subscribe(requester, table.member(0)?.identity()).await?;
    table.handle.start(table.member(0)?).await?;
    let opening = update(requester, ChangeKind::HandStarted).await?;
    let turn = opening.turn.as_ref().ok_or("opening turn")?;
    let legal = &opening.recipient.legal_actions;
    require(
        turn.player_id.0 == table.player(0)?
            && opening.recipient.player_id == turn.player_id
            && legal
                .iter()
                .any(|action| matches!(action, LegalAction::Call { .. })),
        "A has legal opening Call",
    )?;
    let call = PlayerAction::Call {
        payment_selection: None,
    };
    action(requester, &opening, call).await?;
    let view = update(requester, ChangeKind::StateChanged).await?;
    require(
        accepted(requester).await? == view.revision.0,
        "Call accepted",
    )?;
    Ok(view)
}

async fn subscribe(socket: &mut socket::Socket, room: RoomIdentity) -> Result<RoomSnapshot> {
    command(socket, room, "subscribe_room").await?;
    let ServerMessage::RoomSnapshot { snapshot, .. } = socket::receive(socket).await? else {
        return Err("expected explicit subscription snapshot".into());
    };
    require(
        accepted(socket).await? == snapshot.revision.0,
        "subscription ACK",
    )?;
    Ok(snapshot)
}

async fn action(socket: &mut socket::Socket, view: &RoomSnapshot, action: PlayerAction) -> Result {
    let command = ClientMessage::PlayerAction {
        protocol_version: V1,
        command_id: CommandId::from_uuid(uuid::Uuid::from_u128(3)).into(),
        room_id: view.room_id,
        incarnation_id: view.incarnation_id,
        revision: view.revision,
        hand_id: view.hand_id.ok_or("delivered hand")?,
        turn_id: view.turn.as_ref().ok_or("delivered turn")?.turn_id,
        action,
    };
    socket
        .send(Message::Text(serde_json::to_string(&command)?.into()))
        .await?;
    Ok(())
}

async fn update(socket: &mut socket::Socket, expected: ChangeKind) -> Result<RoomSnapshot> {
    match socket::receive(socket).await? {
        ServerMessage::RoomUpdated {
            change_kind,
            snapshot,
            ..
        } if change_kind == expected => Ok(snapshot),
        other => Err(format!("expected {expected:?} update, received {other:?}").into()),
    }
}

fn preserved(before: &RoomSnapshot, delivered: &RoomSnapshot, revision: Revision) -> Result {
    let original_turn = before.turn.as_ref().ok_or("original turn")?;
    let delivered_turn = delivered.turn.as_ref().ok_or("delivered turn")?;
    require(
        delivered.revision.0 == revision
            && (before.room_id, before.incarnation_id)
                == (delivered.room_id, delivered.incarnation_id)
            && (before.hand_id, &before.phase, &before.recipient)
                == (delivered.hand_id, &delivered.phase, &delivered.recipient)
            && (original_turn.turn_id, original_turn.player_id)
                == (delivered_turn.turn_id, delivered_turn.player_id),
        "intent preserves room/incarnation/hand/turn/actor/phase/recipient/legal actions",
    )?;
    let original_deadline = original_turn.deadline.0.value();
    let delivered_deadline = delivered_turn.deadline.0.value();
    let original_remaining = original_deadline
        .checked_sub(before.server_time.0.value())
        .ok_or("original deadline precedes server_time")?;
    let delivered_remaining = delivered_deadline
        .checked_sub(delivered.server_time.0.value())
        .ok_or("delivered deadline precedes server_time")?;
    require(
        delivered_remaining <= original_remaining,
        "remaining time not extended",
    )
}

async fn complete(
    table: &mut Table,
    sockets: [&mut socket::Socket; 2],
    settling: &RoomSnapshot,
) -> Result {
    let request = tokio::time::timeout(Duration::from_secs(5), table.settlements.recv())
        .await?
        .ok_or("settlement request")?;
    let identity = request.outcome().identity();
    require(
        Some(identity.hand_id().into()) == settling.hand_id,
        "fixture hand",
    )?;
    require(request.acknowledge(identity), "exact fixture receipt")?;
    let committed = settling.revision.0.checked_next()?;
    for socket in sockets {
        let completed = update(socket, ChangeKind::HandCompleted).await?;
        let result = completed.last_result.as_ref().ok_or("committed result")?;
        require(
            completed.room_id == settling.room_id
                && completed.incarnation_id == settling.incarnation_id
                && completed.revision.0 == committed
                && Some(result.hand_id) == settling.hand_id,
            "each subscriber receives committed HandCompleted first",
        )?;
        require(
            matches!(socket::receive(socket).await?, ServerMessage::RoomClosed { room_id, incarnation_id, revision, .. }
                if room_id == settling.room_id && incarnation_id == settling.incarnation_id && revision.0 == committed),
            "each terminal follows completion at the same committed revision",
        )?;
        for member in &table.members {
            require(member.seat().is_err(), "released before terminal")?;
        }
    }
    Ok(())
}
