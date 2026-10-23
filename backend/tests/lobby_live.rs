//! Live public discovery through the merged real HTTP and WebSocket application.

#[path = "lobby_live/backpressure.rs"]
mod backpressure;
#[path = "support/database.rs"]
mod database;
#[path = "lobby_live/fifo.rs"]
mod fifo;
#[path = "support/lobby_http.rs"]
mod http;
#[path = "lobby_live/phases.rs"]
mod phases;
#[path = "lobby_live/recovery.rs"]
mod recovery;
#[path = "support/rooms.rs"]
mod rooms;
#[path = "lobby_live/security.rs"]
mod security;
#[path = "lobby_live/wire.rs"]
mod wire;

use http::{Http, Result};
use openholdem_backend::protocol::{dto::views::Phase, events::CommandStatus};
use wire::{connect, hello, receive, snapshot, subscribe};

#[tokio::test]
async fn unseated_subscriptions_receive_http_creation_admission_and_fresh_acknowledged_snapshots()
-> Result<()> {
    // Given registered and guest observers on the actual merged app, without seats.
    let mut http = Http::new().await?;
    let registered = http.fixture.register("LiveReader").await?;
    let guest = http.fixture.guest().await?;
    let creator = http.fixture.guest().await?;
    let joining = http.fixture.guest().await?;
    let mut first = connect(&http, &registered).await?;
    let mut second = connect(&http, &guest).await?;
    hello(&mut first, &registered).await?;
    hello(&mut second, &guest).await?;
    subscribe(&mut first, 1).await?;
    let empty = snapshot(&mut first, true).await?;
    assert_eq!(empty.rooms.len(), 0);
    wire::ack(&mut first, 1, empty.revision).await?;
    subscribe(&mut second, 2).await?;
    let empty = snapshot(&mut second, true).await?;
    assert_eq!(empty.rooms.len(), 0);
    wire::ack(&mut second, 2, empty.revision).await?;
    // When a separate principal creates and another joins through CSRF-protected HTTP.
    let mut body = wire::creation("Protected <&>");
    *body.get_mut("password").ok_or("password")? = serde_json::json!("protected password");
    let reply = http
        .post(&creator, ("/api/v1/rooms", &body.to_string()))
        .await?;
    assert_eq!(reply.status, 200);
    assert!(!reply.raw.contains("protected password"));
    let created = snapshot(&mut first, false).await?;
    let guest_created = snapshot(&mut second, false).await?;
    assert_eq!(created, guest_created);
    let room = created.rooms.first().ok_or("room")?;
    assert!(room.locked);
    assert_eq!(room.phase, Phase::Waiting {});
    let path = format!("/api/v1/rooms/{}/join", room.room_id.0);
    let body = serde_json::json!({"type":"join_room","protocolVersion":1,"commandId":wire::command(3),"roomId":room.room_id,"password":"protected password","buyIn":"2000"}).to_string();
    assert_eq!(http.post(&joining, (&path, &body)).await?.status, 200);
    // Then both receive complete fresh counts, and repeated subscriptions retain every ack in FIFO.
    let joined = snapshot(&mut first, false).await?;
    assert_eq!(
        u32::from(joined.rooms.first().ok_or("joined")?.occupied_seats),
        2
    );
    assert_eq!(snapshot(&mut second, false).await?, joined);
    for id in 4..10 {
        subscribe(&mut first, id).await?;
    }
    let mut acknowledged = Vec::new();
    let mut revision = joined.revision;
    while acknowledged.len() < 6 {
        match receive(&mut first).await? {
            openholdem_backend::protocol::events::ServerMessage::LobbySnapshot { part, .. } => {
                assert_eq!(u32::from(part.part_count), 1);
                assert!(part.revision.0 > joined.revision.0);
                revision = part.revision;
            }
            openholdem_backend::protocol::events::ServerMessage::CommandResult {
                command_id,
                revision: actual,
                status,
                ..
            } => {
                assert_eq!(actual, revision);
                assert_eq!(status, CommandStatus::Accepted {});
                acknowledged.push(command_id.0.to_string());
            }
            other => return Err(format!("unexpected {other:?}").into()),
        }
    }
    assert_eq!(acknowledged, (4..10).map(wire::command).collect::<Vec<_>>());
    first.close(None).await?;
    second.close(None).await?;
    http.close().await
}

#[tokio::test]
async fn maximum_unicode_and_escaped_rooms_are_reconstructed_from_every_bounded_socket_part()
-> Result<()> {
    // Given 128 actual room actors with maximum-character Unicode/escaped names.
    let mut http = Http::new().await?;
    let reader = http.fixture.guest().await?;
    for index in 0..128 {
        let owner = http.fixture.guest().await?;
        let name = if index % 2 == 0 {
            "\u{1f0a1}".repeat(64)
        } else {
            "\"\\\n\t".repeat(16)
        };
        http.rooms
            .create(http.fixture.context(&owner), rooms::creation(&name, 6)?)
            .await?;
    }
    let expected = http.get(Some(&reader), "/api/v1/rooms").await?.snapshot()?;
    let mut socket = connect(&http, &reader).await?;
    hello(&mut socket, &reader).await?;
    // When an unseated subscriber requests the complete registry.
    subscribe(&mut socket, 1).await?;
    let actual = snapshot(&mut socket, true).await?;
    wire::ack(&mut socket, 1, actual.revision).await?;
    // Then all rows survive byte-bounded multipart transport, without private fields.
    assert_eq!(actual.rooms, expected.rooms);
    assert_eq!(actual.rooms.len(), 128);
    socket.close(None).await?;
    http.close().await
}
