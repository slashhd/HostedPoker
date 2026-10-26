use super::{http::Http, rooms};
use futures_util::SinkExt;
use openholdem_backend::{
    protocol::{
        errors::ProtocolError,
        events::{CommandStatus, ServerMessage},
    },
    ws::{RoomIdentity, commands::ActorError, nlhe::NlheAdapter},
};
use serde_json::json;
use tokio_tungstenite::tungstenite::Message;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
#[path = "../../examples/support/admin_socket.rs"]
pub mod socket;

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

pub async fn immediate(subscribed: bool) -> Result {
    let mut http = Http::new().await?;
    let mut sockets = Vec::new();
    let result = immediate_scenario(&mut http, &mut sockets, subscribed)
        .await
        .map_err(|error| error.to_string());
    let mut cleanup = Ok(());
    for socket in &mut sockets {
        if let Err(error) = socket.close(None).await {
            cleanup = Err(error.to_string());
        }
    }
    drop(sockets);
    let shutdown = http.close().await.map_err(|error| error.to_string());
    drop(http);
    cleanup?;
    shutdown?;
    result?;
    println!(
        "authenticated Close: subscribed={subscribed}; ACK then RoomClosed; fence released; same socket lobby/new room; old room unavailable; native close/logout; sockets/server/runtime/auth/database cleaned"
    );
    Ok(())
}

async fn immediate_scenario(
    http: &mut Http,
    sockets: &mut Vec<socket::Socket>,
    subscribed: bool,
) -> Result {
    let token = http.fixture.register("CloseOwner").await?;
    let request = rooms::creation("Close", 2)?;
    let created = http
        .rooms
        .create(http.fixture.context(&token), request)
        .await?;
    let room = created.admission.handle.identity();
    sockets.push(socket::connect(http.address, &token).await?);
    let socket = sockets.last_mut().ok_or("socket")?;
    if subscribed {
        subscribe(socket, room).await?;
    }

    command(socket, room, "close").await?;
    let revision = accepted(socket).await?;
    require(
        matches!(socket::receive(socket).await?, ServerMessage::RoomClosed {
        room_id, incarnation_id, revision: terminal, ..
    } if room_id.0 == room.room_id && incarnation_id.0 == room.incarnation_id && terminal.0 == revision),
        "exact terminal",
    )?;
    require(
        created.admission.handle.seat().is_err(),
        "membership released before terminal",
    )?;
    require(
        matches!(
            created
                .actor
                .snapshot::<NlheAdapter>(&created.admission.handle)
                .await,
            Err(ActorError::Closed)
        ),
        "native old snapshot unavailable",
    )?;
    command(socket, room, "request_snapshot").await?;
    require(
        matches!(
            socket::receive(socket).await?,
            ServerMessage::Error {
                error: ProtocolError::RoomUnavailable {},
                ..
            }
        ),
        "wire old snapshot unavailable",
    )?;
    let listing = http.get(Some(&token), "/api/v1/rooms").await?.snapshot()?;
    require(listing.rooms.is_empty(), "runtime retired registry")?;
    let path = format!("/api/v1/rooms/{}/join", room.room_id);
    let body = json!({"type":"join_room","protocolVersion":1,"commandId":"00000000-0000-0000-0000-000000000004","roomId":room.room_id.to_string(),"password":null,"buyIn":"2000"}).to_string();
    let reply = http.post(&token, (&path, &body)).await?;
    require(
        reply.status == 404 && reply.raw.len() <= 65_536,
        "bounded old HTTP join unavailable",
    )?;
    socket.send(Message::Text(json!({"type":"subscribe_lobby","protocolVersion":1,"commandId":"00000000-0000-0000-0000-000000000003"}).to_string().into())).await?;
    require(
        matches!(
            socket::receive(socket).await?,
            ServerMessage::LobbySnapshot { .. }
        ),
        "lobby continues",
    )?;
    accepted(socket).await?;
    let request = rooms::creation("Next", 2)?;
    let next = http
        .rooms
        .create(http.fixture.context(&token), request)
        .await?;
    require(next.admission.granted, "seat fence reusable")?;
    command(socket, next.admission.handle.identity(), "subscribe_room").await?;
    new_room_snapshot(socket, next.admission.handle.identity()).await?;
    native_close(socket, &next).await?;
    socket.close(None).await?;
    sockets.clear();
    let logout = rooms::logout(&token)?;
    http.fixture.service.mutate(logout).await?;
    Ok(())
}

async fn new_room_snapshot(socket: &mut socket::Socket, identity: RoomIdentity) -> Result {
    let mut snapshot = false;
    for _ in 0..4 {
        match socket::receive(socket).await? {
            ServerMessage::LobbyUpdated { .. } => {}
            ServerMessage::RoomSnapshot { snapshot: view, .. } => {
                require(view.room_id.0 == identity.room_id, "new room binding")?;
                snapshot = true;
            }
            ServerMessage::CommandResult {
                status: CommandStatus::Accepted {},
                ..
            } if snapshot => return Ok(()),
            other => return Err(format!("unexpected new-room frame {other:?}").into()),
        }
    }
    Err("new room acknowledgement missing".into())
}

async fn native_close(
    socket: &mut socket::Socket,
    room: &openholdem_backend::ws::runtime::CreatedRoom,
) -> Result {
    let revision = room.actor.request_close(&room.admission.handle).await?;
    for _ in 0..4 {
        match socket::receive(socket).await? {
            ServerMessage::LobbyUpdated { .. } => {}
            ServerMessage::RoomClosed {
                revision: terminal, ..
            } => {
                require(
                    terminal.0 == revision && room.admission.handle.seat().is_err(),
                    "native close terminal fence",
                )?;
                return Ok(());
            }
            other => return Err(format!("unexpected native close frame {other:?}").into()),
        }
    }
    Err("native terminal missing".into())
}
