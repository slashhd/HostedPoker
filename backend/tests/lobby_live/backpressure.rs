use super::{
    http::{Http, Result},
    rooms, wire,
};
use futures_util::StreamExt;
use openholdem_backend::protocol::events::ServerMessage;
use std::time::Duration;
use tokio_tungstenite::{
    MaybeTlsStream,
    tungstenite::{Message, client::IntoClientRequest},
};

#[tokio::test]
async fn slow_multipart_observer_does_not_block_a_healthy_socket_or_room_admission() -> Result<()> {
    let mut http = Http::new().await?;
    let reader = http.fixture.guest().await?;
    let slow_reader = http.fixture.guest().await?;
    let mut slow = slow_socket(&http, &slow_reader).await?;
    wire::hello(&mut slow, &slow_reader).await?;
    wire::subscribe(&mut slow, 2).await?;
    let initial = wire::snapshot(&mut slow, true).await?;
    wire::ack(&mut slow, 2, initial.revision).await?;
    assert_eq!(initial.rooms.len(), 0);
    let mut identities = Vec::new();
    for _ in 0..128 {
        let owner = http.fixture.guest().await?;
        identities.push(
            http.rooms
                .create(
                    http.fixture.context(&owner),
                    rooms::creation(&"\u{1f0a1}".repeat(64), 6)?,
                )
                .await?
                .admission
                .handle
                .identity(),
        );
    }
    let mut fast = wire::connect(&http, &reader).await?;
    wire::hello(&mut fast, &reader).await?;
    wire::subscribe(&mut fast, 1).await?;
    let initial = wire::snapshot(&mut fast, true).await?;
    wire::ack(&mut fast, 1, initial.revision).await?;
    let mut revision = initial.revision;
    for identity in identities.iter().take(64) {
        let joining = http.fixture.guest().await?;
        http.rooms
            .join(http.fixture.context(&joining), rooms::join(*identity))
            .await?;
        let fresh = wire::snapshot(&mut fast, false).await?;
        assert_eq!(fresh.rooms.len(), 128);
        assert!(fresh.revision.0 > revision.0);
        assert_eq!(
            u32::from(
                fresh
                    .rooms
                    .iter()
                    .find(|room| room.room_id.0 == identity.room_id)
                    .ok_or("joined room")?
                    .occupied_seats
            ),
            2
        );
        revision = fresh.revision;
    }
    let drained = tokio::time::timeout(Duration::from_secs(10), async {
        let mut parts = 0;
        for _ in 0..256 {
            match slow.next().await {
                Some(Ok(Message::Text(text))) => {
                    assert!(text.len() <= 65_536);
                    assert!(matches!(
                        serde_json::from_str::<ServerMessage>(&text)?,
                        ServerMessage::LobbyUpdated { .. }
                    ));
                    parts += 1;
                }
                None | Some(Err(_) | Ok(Message::Close(_))) => {
                    return Ok::<_, Box<dyn std::error::Error>>(parts);
                }
                other => return Err(format!("unexpected slow frame {other:?}").into()),
            }
        }
        Err("slow observer did not close under bounded pressure".into())
    })
    .await??;
    assert!(
        drained < 128,
        "all 64 multipart updates reached the unread observer"
    );
    wire::subscribe(&mut fast, 3).await?;
    let fresh = wire::snapshot(&mut fast, true).await?;
    wire::ack(&mut fast, 3, fresh.revision).await?;
    assert_eq!(
        fresh
            .rooms
            .iter()
            .filter(|room| u32::from(room.occupied_seats) == 2)
            .count(),
        64
    );
    println!(
        "64 real admissions: healthy observer reconstructed 64 complete 128-room multipart updates; slow observer closed after {drained} buffered parts"
    );
    fast.close(None).await?;
    http.close().await
}

async fn slow_socket(
    http: &Http,
    token: &openholdem_backend::auth::SessionToken,
) -> Result<wire::Socket> {
    let tcp = tokio::net::TcpSocket::new_v4()?;
    tcp.set_recv_buffer_size(8192)?;
    let stream = tcp.connect(http.address).await?;
    let mut request = format!("ws://{}/ws", http.address).into_client_request()?;
    request
        .headers_mut()
        .insert("origin", "https://poker.example".parse()?);
    request
        .headers_mut()
        .insert("sec-websocket-protocol", "openholdem.v1".parse()?);
    request.headers_mut().insert(
        "cookie",
        format!("__Host-openholdem={}", token.expose()).parse()?,
    );
    let (slow, _) = tokio_tungstenite::client_async(request, MaybeTlsStream::Plain(stream)).await?;
    Ok(slow)
}
