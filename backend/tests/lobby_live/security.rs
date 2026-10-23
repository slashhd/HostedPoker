use super::{
    http::{Http, Result},
    rooms, wire,
};
use futures_util::{SinkExt, StreamExt};
use openholdem_backend::auth::{AuthError, Clock, Timestamp};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use tokio_tungstenite::tungstenite::Message;

#[derive(Debug)]
struct TestClock(AtomicU64);

impl Clock for TestClock {
    fn now(&self) -> std::result::Result<Timestamp, AuthError> {
        Timestamp::new(self.0.load(Ordering::SeqCst))
    }
}

#[tokio::test]
async fn server_push_preserves_registered_durable_idle_and_expired_source_does_not_starve_guest()
-> Result<()> {
    // Given an unseated registered capture source and an independent healthy guest.
    let clock = Arc::new(TestClock(AtomicU64::new(1_000_000)));
    let fixture = rooms::Fixture::with_clock(clock.clone()).await?;
    let mut http = Http::with_fixture(fixture).await?;
    let reader = http.fixture.register("IdleObserver").await?;
    let guest = http.fixture.guest().await?;
    let creator = http.fixture.guest().await?;
    let next_creator = http.fixture.guest().await?;
    let mut source = wire::connect(&http, &reader).await?;
    wire::hello(&mut source, &reader).await?;
    wire::subscribe(&mut source, 1).await?;
    let initial = wire::snapshot(&mut source, true).await?;
    wire::ack(&mut source, 1, initial.revision).await?;
    let mut healthy = wire::connect(&http, &guest).await?;
    wire::hello(&mut healthy, &guest).await?;
    wire::subscribe(&mut healthy, 2).await?;
    let initial = wire::snapshot(&mut healthy, true).await?;
    wire::ack(&mut healthy, 2, initial.revision).await?;
    wire::subscribe(&mut source, 3).await?;
    let initial = wire::snapshot(&mut source, true).await?;
    wire::ack(&mut source, 3, initial.revision).await?;
    http.fixture
        .service
        .session(None, rooms::address(500))
        .await?;
    source.send(Message::Text("{}".into())).await?;
    assert!(matches!(
        wire::receive(&mut source).await?,
        openholdem_backend::protocol::events::ServerMessage::Error {
            error: openholdem_backend::protocol::errors::ProtocolError::InvalidMessage {},
            ..
        }
    ));
    http.fixture
        .service
        .session(None, rooms::address(501))
        .await?;
    http.fixture.service.authenticate(reader.clone()).await?;
    let before: (i64, i64) = sqlx::query_as("SELECT last_seen_at, idle_expires_at FROM sessions")
        .fetch_one(http.fixture.database.pool())
        .await?;
    // When only other principals create rooms and trigger server-generated updates.
    clock.0.store(1_000_100, Ordering::SeqCst);
    http.post(
        &creator,
        (
            "/api/v1/rooms",
            &wire::creation("Foreign activity").to_string(),
        ),
    )
    .await?;
    assert_eq!(wire::snapshot(&mut source, false).await?.rooms.len(), 1);
    assert_eq!(wire::snapshot(&mut healthy, false).await?.rooms.len(), 1);
    let after: (i64, i64) = sqlx::query_as("SELECT last_seen_at, idle_expires_at FROM sessions")
        .fetch_one(http.fixture.database.pool())
        .await?;
    // Then observer durable idle is unchanged, and its real expiry cannot block the guest.
    assert_eq!(after, before);
    clock.0.store(1_043_201, Ordering::SeqCst);
    http.post(
        &next_creator,
        ("/api/v1/rooms", &wire::creation("After expiry").to_string()),
    )
    .await?;
    assert_eq!(wire::snapshot(&mut healthy, false).await?.rooms.len(), 2);
    closed(&mut source).await?;
    http.fixture.service.mutate(rooms::logout(&guest)?).await?;
    closed(&mut healthy).await?;
    http.close().await
}

#[tokio::test]
async fn subscription_before_valid_csrf_hello_closes_without_lobby_data() -> Result<()> {
    // Given an upgraded authenticated socket that has not proved CSRF.
    let mut http = Http::new().await?;
    let reader = http.fixture.guest().await?;
    let mut socket = wire::connect(&http, &reader).await?;
    // When a lobby command precedes hello.
    wire::subscribe(&mut socket, 1).await?;
    // Then even welcome and public lobby rows are withheld.
    closed(&mut socket).await?;
    let mut socket = wire::connect(&http, &reader).await?;
    socket.send(Message::Text(serde_json::json!({"type":"hello","protocolVersion":1,"commandId":wire::command(1),"csrfToken":"forged"}).to_string().into())).await?;
    closed(&mut socket).await?;
    http.close().await
}

async fn closed(socket: &mut wire::Socket) -> Result<()> {
    let frame = tokio::time::timeout(Duration::from_secs(5), socket.next()).await?;
    assert!(matches!(frame, None | Some(Err(_) | Ok(Message::Close(_)))));
    Ok(())
}
