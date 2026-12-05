use super::{Fixture, Result};
use crate::{auth::SessionToken, protocol::dto::rest::RestResponse};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub(super) async fn join(fixture: &Fixture, token: &SessionToken) -> Result {
    let body = serde_json::json!({
        "type": "join_room", "protocolVersion": 1,
        "commandId": uuid::Uuid::from_u128(30).to_string(),
        "roomId": fixture.room.room_id.to_string(),
        "password": null, "buyIn": "2400"
    })
    .to_string();
    let request = format!(
        "POST /api/v1/rooms/{}/join HTTP/1.1\r\nHost: {}\r\nOrigin: https://poker.example\r\nContent-Type: application/json\r\nCookie: __Host-openholdem={}\r\nX-CSRF-Token: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        fixture.room.room_id,
        fixture.address,
        token.expose(),
        token.csrf().expose(),
        body.len()
    );
    let mut stream = tokio::net::TcpStream::connect(fixture.address).await?;
    stream.write_all(request.as_bytes()).await?;
    let mut bytes = Vec::new();
    stream.take(262_144).read_to_end(&mut bytes).await?;
    let response = String::from_utf8(bytes)?;
    let (headers, body) = response.split_once("\r\n\r\n").ok_or("HTTP headers")?;
    assert!(headers.starts_with("HTTP/1.1 200"), "{response}");
    assert!(
        matches!(serde_json::from_str::<RestResponse>(body)?, RestResponse::JoinedRoom { room_id, incarnation_id, .. }
        if room_id.0 == fixture.room.room_id && incarnation_id.0 == fixture.room.incarnation_id)
    );
    Ok(())
}
