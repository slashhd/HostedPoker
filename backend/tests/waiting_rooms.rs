//! Waiting-table scope on the existing authenticated HTTP/WebSocket harness.

#[path = "support/database.rs"]
mod database;
#[path = "support/http_server.rs"]
mod http;
#[path = "support/room_fixture.rs"]
mod rooms;
#[path = "../examples/support/socket_transport.rs"]
mod socket;
#[path = "support/close_wire.rs"]
mod wire;

use futures_util::SinkExt;
use http::Http;
use openholdem_backend::{
    protocol::{
        errors::ProtocolError,
        events::{CommandStatus, ServerMessage},
    },
    ws::{
        admission::CreateRoom,
        handler::WsState,
        settings::{RoomSettings, RoomSettingsInput},
    },
};
use serde_json::json;
use tokio_tungstenite::tungstenite::Message;

#[tokio::test]
async fn waiting_scope_rejects_start_but_keeps_live_snapshots_and_leave() -> rooms::TestResult {
    let (mut http, service) =
        Http::start_with_ws(rooms::Fixture::new().await?, WsState::waiting_rooms).await?;
    let creator = http.fixture.guest().await?;
    let guest = http.fixture.guest().await?;
    let mut input = RoomSettingsInput::defaults("Local waiting table")?;
    input.seats = 2;
    input.visuals = false;
    let created = service
        .create(
            http.fixture.context(&creator),
            CreateRoom {
                hidden: false,
                settings: RoomSettings::parse(input)?,
                password: None,
            },
        )
        .await?;
    let identity = created.admission.handle.identity();
    service
        .join(http.fixture.context(&guest), rooms::join(identity))
        .await?;
    let mut admin = socket::connect(http.address, &creator).await?;
    let mut member = socket::connect(http.address, &guest).await?;
    wire::subscribe(&mut admin, identity).await?;
    wire::subscribe(&mut member, identity).await?;

    // Both players are ready: without the scope guard this would start a real hand.
    command(&mut admin, identity, ("start", 3)).await?;
    assert!(matches!(
        socket::receive(&mut admin).await?,
        ServerMessage::Error {
            error: ProtocolError::IllegalAction {},
            ..
        }
    ));
    command(&mut member, identity, ("leave_room", 3)).await?;
    wire::accepted(&mut member).await?;
    match socket::receive(&mut admin).await? {
        ServerMessage::RoomUpdated { snapshot, .. } => {
            assert_eq!(snapshot.seats.len(), 1);
        }
        other => return Err(format!("expected live departure, got {other:?}").into()),
    }
    command(&mut admin, identity, ("request_snapshot", 4)).await?;
    match socket::receive(&mut admin).await? {
        ServerMessage::RoomSnapshot { snapshot, .. } => {
            assert_eq!(snapshot.seats.len(), 1);
        }
        other => return Err(format!("expected fresh snapshot, got {other:?}").into()),
    }
    wire::accepted(&mut admin).await?;
    let (status, body) = http.get(Some(&creator), "/api/v1/rooms").await?;
    let lobby = http::snapshot(status, serde_json::from_str(&body)?)?;
    assert_eq!(
        u32::from(lobby.rooms.first().ok_or("room")?.occupied_seats),
        1
    );
    admin.close(None).await?;
    member.close(None).await?;
    http.close().await
}

#[tokio::test]
async fn default_transport_still_allows_start() -> rooms::TestResult {
    let (mut http, service) = Http::start(rooms::Fixture::new().await?).await?;
    let creator = http.fixture.guest().await?;
    let guest = http.fixture.guest().await?;
    let created = service
        .create(
            http.fixture.context(&creator),
            rooms::creation("Full transport", 2)?,
        )
        .await?;
    let identity = created.admission.handle.identity();
    service
        .join(http.fixture.context(&guest), rooms::join(identity))
        .await?;
    let mut admin = socket::connect(http.address, &creator).await?;

    command(&mut admin, identity, ("start", 3)).await?;

    wire::accepted(&mut admin).await?;
    admin.close(None).await?;
    http.close().await
}

#[tokio::test]
async fn waiting_scope_accepts_sole_admin_settings_before_first_hand() -> rooms::TestResult {
    let (mut http, service) =
        Http::start_with_ws(rooms::Fixture::new().await?, WsState::waiting_rooms).await?;
    let creator = http.fixture.guest().await?;
    let created = service
        .create(
            http.fixture.context(&creator),
            rooms::creation("Before", 2)?,
        )
        .await?;
    let identity = created.admission.handle.identity();
    let mut admin = socket::connect(http.address, &creator).await?;
    wire::subscribe(&mut admin, identity).await?;

    settings(&mut admin, identity).await?;

    match socket::receive(&mut admin).await? {
        ServerMessage::RoomUpdated { snapshot, .. } => {
            assert_eq!(snapshot.settings.name, "Waiting replacement");
            assert_eq!(snapshot.settings.starting_stack.0.value(), 2400);
            assert_eq!(snapshot.revision.0.value(), 1);
            assert!(snapshot.hand_id.is_none());
            assert_eq!(snapshot.seats.len(), 1);
            let seat = snapshot.seats.first().ok_or("admin seat")?;
            assert_eq!(seat.player_id, snapshot.admin_id);
            assert_eq!(seat.stack.0.value(), 2400);
            let inventory = seat.inventory.as_ref().ok_or("custom inventory")?;
            let counts: Vec<_> = inventory
                .iter()
                .map(|chip| (chip.denomination.0.value(), u32::from(chip.count)))
                .collect();
            assert_eq!(counts, vec![(1, 0), (3, 800)]);
        }
        other => return Err(format!("expected settings update, got {other:?}").into()),
    }
    assert_eq!(wire::accepted(&mut admin).await?.value(), 1);
    admin.close(None).await?;
    http.close().await
}

#[tokio::test]
async fn waiting_scope_settings_keep_second_seat_and_role_guards() -> rooms::TestResult {
    let (mut http, service) =
        Http::start_with_ws(rooms::Fixture::new().await?, WsState::waiting_rooms).await?;
    let creator = http.fixture.guest().await?;
    let guest = http.fixture.guest().await?;
    let created = service
        .create(
            http.fixture.context(&creator),
            rooms::creation("Before", 2)?,
        )
        .await?;
    let identity = created.admission.handle.identity();
    service
        .join(http.fixture.context(&guest), rooms::join(identity))
        .await?;
    for (token, expected) in [
        (&creator, ProtocolError::IllegalAction {}),
        (&guest, ProtocolError::Forbidden {}),
    ] {
        let mut requester = socket::connect(http.address, token).await?;
        settings(&mut requester, identity).await?;
        match socket::receive(&mut requester).await? {
            ServerMessage::CommandResult {
                command_id,
                revision,
                status: CommandStatus::Rejected { error },
                ..
            } => {
                assert_eq!(
                    command_id.0.to_string(),
                    "00000000-0000-0000-0000-000000000020"
                );
                assert_eq!(revision.0.value(), 1);
                assert_eq!(error, expected);
            }
            other => return Err(format!("expected settings rejection, got {other:?}").into()),
        }
        requester.close(None).await?;
    }
    assert_eq!(created.admission.handle.settings()?.name(), "Before");
    assert_eq!(created.admission.handle.occupancy()?.0, 2);
    http.close().await
}

async fn settings(
    socket: &mut socket::Socket,
    room: openholdem_backend::ws::RoomIdentity,
) -> rooms::TestResult {
    socket
        .send(Message::Text(
            json!({
                "type":"update_settings", "protocolVersion":1,
                "commandId":"00000000-0000-0000-0000-000000000020",
                "roomId":room.room_id.to_string(), "incarnationId":room.incarnation_id.to_string(),
                "settings":{
                    "name":"Waiting replacement", "seats":6, "smallBlind":"10", "bigBlind":"20",
                    "startingStack":"2400", "minBuyIn":"1000", "maxBuyIn":"10000",
                    "timer":{"type":"seconds30"}, "visualsEnabled":true,
                    "chipMode":{"type":"custom", "startingInventory":[
                        {"denomination":"1", "count":0}, {"denomination":"3", "count":800}
                    ]}
                }
            })
            .to_string()
            .into(),
        ))
        .await?;
    Ok(())
}

async fn command(
    socket: &mut socket::Socket,
    room: openholdem_backend::ws::RoomIdentity,
    intent: (&str, u32),
) -> rooms::TestResult {
    let (kind, id) = intent;
    socket
        .send(Message::Text(
            json!({
                "type": kind, "protocolVersion": 1,
                "commandId": format!("00000000-0000-0000-0000-{id:012}"),
                "roomId": room.room_id.to_string(),
                "incarnationId": room.incarnation_id.to_string(),
            })
            .to_string()
            .into(),
        ))
        .await?;
    Ok(())
}
