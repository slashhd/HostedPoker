use super::{
    rooms::TestResult,
    support::{self, Harness},
};
use futures_util::{SinkExt, StreamExt};
use openholdem_backend::protocol::{errors::ProtocolError, events::ServerMessage};
use serde_json::json;
use std::time::Duration;
use tokio_tungstenite::tungstenite::{Error, Message};

#[tokio::test]
async fn handshake_rejects_forged_protocol_query_and_duplicate_headers() -> TestResult {
    let mut harness = Harness::new().await?;
    for header in [
        "origin",
        "cookie",
        "sec-websocket-protocol",
        "sec-websocket-key",
        "authorization",
    ] {
        let mut request = harness.request(0)?;
        let value = request
            .headers()
            .get(header)
            .cloned()
            .unwrap_or("forged".parse()?);
        request.headers_mut().append(header, value.clone());
        request.headers_mut().append(header, value);
        let (status, _) = super::raw::upgrade(harness.address, request).await?;
        assert_eq!(status, 400, "duplicate {header}");
    }
    for (header, value) in [
        ("sec-websocket-protocol", "other.v1"),
        (
            "cookie",
            "__Host-openholdem=0000000000000000000000000000000000000000000000000000000000000000",
        ),
    ] {
        let mut request = harness.request(0)?;
        request.headers_mut().insert(header, value.parse()?);
        assert!(matches!(
            tokio_tungstenite::connect_async(request).await,
            Err(Error::Http(_))
        ));
    }
    let mut request = harness.request(0)?;
    *request.uri_mut() = format!("ws://{}/ws?token=forged", harness.address).parse()?;
    assert!(
        matches!(tokio_tungstenite::connect_async(request).await, Err(Error::Http(response)) if response.status() == 400)
    );
    harness.close().await
}

#[tokio::test]
async fn malformed_identity_foreign_room_and_future_controls_are_typed_rejections() -> TestResult {
    let mut harness = Harness::new().await?;
    let stranger = harness.fixture.guest().await?;
    let mut request = harness.request(0)?;
    request.headers_mut().insert(
        "cookie",
        format!("__Host-openholdem={}", stranger.expose()).parse()?,
    );
    let (mut socket, _) = tokio_tungstenite::connect_async(request).await?;
    support::hello(&mut socket, &stranger).await?;
    let room = harness.identity();
    socket
        .send(Message::Text(
            json!({"type":"subscribe_room","protocolVersion":1,"commandId":support::COMMAND,
        "roomId":room.room_id.to_string(),"incarnationId":room.incarnation_id.to_string()})
            .to_string()
            .into(),
        ))
        .await?;
    assert!(matches!(
        support::receive(&mut socket).await?,
        ServerMessage::Error {
            error: ProtocolError::Forbidden {},
            ..
        }
    ));
    for text in ["{".to_owned(), json!({"type":"subscribe_lobby","protocolVersion":1,"commandId":support::COMMAND,"playerId":harness.members[0].seat()?.player_id.to_string()}).to_string()] {
        socket.send(Message::Text(text.into())).await?;
        assert!(matches!(support::receive(&mut socket).await?, ServerMessage::Error { error: ProtocolError::InvalidMessage {}, .. }));
    }
    socket
        .send(Message::Text(
            json!({"type":"subscribe_lobby","protocolVersion":1,"commandId":support::COMMAND})
                .to_string()
                .into(),
        ))
        .await?;
    assert!(matches!(
        support::receive(&mut socket).await?,
        ServerMessage::LobbySnapshot { part, .. } if part.rooms.len() == 1 && u32::from(part.part_count) == 1
    ));
    assert!(matches!(
        support::receive(&mut socket).await?,
        ServerMessage::CommandResult {
            status: openholdem_backend::protocol::events::CommandStatus::Accepted {},
            ..
        }
    ));
    socket.send(Message::Text(json!({"type":"pause","protocolVersion":1,"commandId":support::COMMAND,"roomId":room.room_id.to_string(),"incarnationId":room.incarnation_id.to_string()}).to_string().into())).await?;
    assert!(matches!(
        support::receive(&mut socket).await?,
        ServerMessage::Error {
            error: ProtocolError::IllegalAction {},
            ..
        }
    ));
    harness.close().await
}

#[tokio::test]
async fn unmasked_frame_is_rejected_on_actual_socket() -> TestResult {
    let mut harness = Harness::new().await?;
    let mut socket = harness.connect(0).await?;
    support::hello(&mut socket, &harness.tokens[0]).await?;
    let bytes = [0x81, 0x02, b'{', b'}'];
    let tokio_tungstenite::MaybeTlsStream::Plain(stream) = socket.get_mut() else {
        return Err("plain TCP".into());
    };
    tokio::io::AsyncWriteExt::write_all(stream, &bytes).await?;
    support::closed(&mut socket).await?;
    harness.close().await
}

#[tokio::test]
async fn hello_deadline_releases_socket_reservations() -> TestResult {
    let mut harness = Harness::new().await?;
    let mut first = harness.connect(0).await?;
    let second = harness.connect(0).await?;
    assert!(
        matches!(tokio_tungstenite::connect_async(harness.request(0)?).await, Err(Error::Http(response)) if response.status() == 429)
    );
    support::closed(&mut first).await?;
    drop(second);
    let mut restored = harness.connect(0).await?;
    support::hello(&mut restored, &harness.tokens[0]).await?;
    harness.close().await
}

#[tokio::test]
async fn heartbeat_pings_at_fifteen_and_closes_dead_socket_at_thirty() -> TestResult {
    let mut harness = Harness::new().await?;
    let mut socket = harness.connect(0).await?;
    support::hello(&mut socket, &harness.tokens[0]).await?;
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(15)).await;
    let ping = socket.next().await.ok_or("ping")??;
    assert!(matches!(ping, Message::Ping(_)));
    tokio::time::advance(Duration::from_secs(15)).await;
    tokio::task::yield_now().await;
    tokio::time::resume();
    support::closed(&mut socket).await?;
    harness.close().await
}

#[tokio::test]
async fn shared_principal_burst_budget_closes_flood_without_blocking_other_player() -> TestResult {
    let mut harness = Harness::new().await?;
    let mut first = harness.connect(0).await?;
    let mut second = harness.connect(0).await?;
    support::hello(&mut first, &harness.tokens[0]).await?;
    support::hello(&mut second, &harness.tokens[0]).await?;
    for _ in 0..8 {
        first.send(Message::Text("{".into())).await?;
        assert!(matches!(
            support::receive(&mut first).await?,
            ServerMessage::Error { .. }
        ));
    }
    second.send(Message::Text("{".into())).await?;
    support::closed(&mut second).await?;
    let mut other = harness.connect(1).await?;
    support::hello(&mut other, &harness.tokens[1]).await?;
    support::subscribe(&mut other, harness.identity()).await?;
    harness.close().await
}
