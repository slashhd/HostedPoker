use super::{
    rooms,
    support::{self, Harness, Socket},
};
use futures_util::SinkExt;
use openholdem_backend::{
    auth::{RequestPolicy, TransportSecurity},
    protocol::events::ServerMessage,
};
use tokio_tungstenite::tungstenite::Message;

pub fn policy() -> Result<RequestPolicy, openholdem_backend::auth::AuthError> {
    RequestPolicy::new(support::ORIGIN, TransportSecurity::Https)
}

pub async fn fence(harness: &Harness) -> rooms::TestResult {
    harness
        .fixture
        .service
        .session(None, rooms::address(500))
        .await?;
    Ok(())
}

pub async fn settle(harness: &Harness, socket: &mut Socket) -> rooms::TestResult {
    support::subscribe(socket, harness.identity()).await?;
    support::subscribe(socket, harness.identity()).await?;
    fence(harness).await?;
    invalid_roundtrip(socket).await?;
    fence(harness).await
}

pub async fn invalid_roundtrip(socket: &mut Socket) -> rooms::TestResult {
    socket.send(Message::Text("{}".into())).await?;
    assert!(matches!(
        support::receive(socket).await?,
        ServerMessage::Error { .. }
    ));
    Ok(())
}

pub async fn metadata(harness: &Harness) -> support::Result<(i64, i64, i64)> {
    Ok(
        sqlx::query_as("SELECT last_seen_at, idle_expires_at, absolute_expires_at FROM sessions")
            .fetch_one(harness.fixture.database.pool())
            .await?,
    )
}

pub async fn disconnect(socket: &mut Socket) -> rooms::TestResult {
    socket.close(None).await?;
    support::closed(socket).await
}
