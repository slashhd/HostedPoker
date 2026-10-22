//! Authenticated discovery over real TCP HTTP and the shared authoritative registry.

#[path = "support/lobby_actor.rs"]
mod actor;
#[path = "support/database.rs"]
mod database;
#[path = "support/lobby_http.rs"]
mod http;
#[path = "room_mutations/policy.rs"]
mod mutation_policy;
#[path = "room_mutations/security.rs"]
mod mutation_security;
#[path = "room_mutations/scenarios.rs"]
mod mutations;
#[path = "support/rooms.rs"]
mod rooms;

#[tokio::test]
async fn creation_discovery_and_live_counts_follow_actor_state() -> http::Result<()> {
    mutations::creation_discovery_and_live_counts_follow_actor_state().await
}

#[tokio::test]
async fn code_join_does_not_bypass_password_or_capacity() -> http::Result<()> {
    mutations::code_join_does_not_bypass_password_or_capacity().await
}

use http::{Http, Result};
use openholdem_backend::{
    auth::Password,
    protocol::{dto::views::Phase, errors::ProtocolError},
    ws::{
        admission::AdmissionError,
        settings::{RoomSettings, RoomSettingsInput},
    },
};

#[tokio::test]
async fn discovery_denies_missing_bootstrap_and_revoked_sessions() -> Result<()> {
    // Given an unregistered bootstrap and a revoked guest.
    let mut http = Http::new().await?;
    let bootstrap = http
        .fixture
        .service
        .session(None, rooms::address(1))
        .await?;
    let revoked = http.fixture.guest().await?;
    http.fixture
        .service
        .mutate(rooms::logout(&revoked)?)
        .await?;
    for token in [None, Some(&bootstrap.token), Some(&revoked)] {
        // When discovery is requested without a live principal.
        let reply = http.get(token, "/api/v1/rooms").await?;
        // Then no room metadata is disclosed.
        assert_eq!(reply.status, 401);
        assert!(matches!(
            reply.body,
            openholdem_backend::protocol::dto::rest::RestResponse::Error {
                error: ProtocolError::Unauthorized {},
                ..
            }
        ));
    }
    http.close().await
}

#[tokio::test]
async fn unseated_registered_and_guest_principals_discover_an_empty_lobby() -> Result<()> {
    // Given two authenticated principals without room seats.
    let mut http = Http::new().await?;
    let registered = http.fixture.register("DiscoveryReader").await?;
    let guest = http.fixture.guest().await?;
    for token in [&registered, &guest] {
        // When each requests the whole HTTP snapshot.
        let reply = http.get(Some(token), "/api/v1/rooms").await?;
        // Then the typed response uses a canonical decimal revision and no rooms.
        let wire: serde_json::Value = serde_json::from_str(&reply.raw)?;
        assert!(
            wire.pointer("/snapshot/revision")
                .is_some_and(serde_json::Value::is_string)
        );
        assert_eq!(reply.snapshot()?.rooms.len(), 0);
    }
    http.close().await
}

#[tokio::test]
async fn protected_rooms_publish_exact_settings_but_no_credentials_or_game_payload() -> Result<()> {
    // Given a protected custom room and an unrelated authenticated reader.
    let mut http = Http::new().await?;
    let owner = http.fixture.guest().await?;
    let reader = http.fixture.guest().await?;
    let mut input = RoomSettingsInput::defaults("Protected <&>")?;
    input.custom = Some(vec![(100, 19), (25, 4), (1, 0)]);
    let mut creation = rooms::creation("unused", 6)?;
    creation.settings = RoomSettings::parse(input)?;
    creation.password = Some(Password::room("discovery password")?);
    let room = http
        .fixture
        .registry
        .create(http.fixture.context(&owner), creation)
        .await?;
    // When an unseated reader discovers the room.
    let reply = http.get(Some(&reader), "/api/v1/rooms").await?;
    // Then strict DTO decoding admits public metadata only, never secret fields.
    for secret in [
        "discovery password",
        "$argon2",
        "password",
        "ownCards",
        "recipient",
        "board",
        "seats\": [",
    ] {
        assert!(!reply.raw.contains(secret));
    }
    let snapshot = reply.snapshot()?;
    let summary = snapshot.rooms.first().ok_or("summary")?;
    assert_eq!(summary.room_id, room.handle.identity().room_id.into());
    assert_eq!(summary.code, room.handle.code()?);
    assert_eq!(summary.name, "Protected <&>");
    assert!(summary.locked);
    assert!(matches!(summary.phase, Phase::Waiting {}));
    let settings = serde_json::to_value(&summary.settings)?;
    assert_eq!(
        settings.get("startingStack"),
        Some(&serde_json::json!("2000"))
    );
    assert_eq!(settings.get("minBuyIn"), Some(&serde_json::json!("2000")));
    assert_eq!(
        settings.pointer("/chipMode/startingInventory"),
        Some(&serde_json::json!([
            {"denomination":"1","count":0}, {"denomination":"25","count":4}, {"denomination":"100","count":19}
        ]))
    );
    http.close().await
}

#[tokio::test]
async fn discovery_returns_all_128_rooms_and_creation_rejects_the_129th() -> Result<()> {
    // Given the supported room limit, each with its own authenticated creator.
    let mut http = Http::new().await?;
    let reader = http.fixture.guest().await?;
    for index in 0..128 {
        let owner = http.fixture.guest().await?;
        http.fixture
            .registry
            .create(
                http.fixture.context(&owner),
                rooms::creation(&format!("Room {index}"), 6)?,
            )
            .await?;
    }
    let owner = http.fixture.guest().await?;
    assert!(matches!(
        http.fixture
            .registry
            .create(
                http.fixture.context(&owner),
                rooms::creation("Overflow", 6)?
            )
            .await,
        Err(AdmissionError::RoomLimit)
    ));
    // When discovery reads the complete registry.
    let snapshot = http.get(Some(&reader), "/api/v1/rooms").await?.snapshot()?;
    // Then nothing is truncated, duplicated or cross-contaminated.
    assert_eq!(snapshot.rooms.len(), 128);
    let ids: std::collections::HashSet<_> =
        snapshot.rooms.iter().map(|room| room.room_id.0).collect();
    assert_eq!(ids.len(), 128);
    assert!(
        snapshot
            .rooms
            .iter()
            .all(|room| u32::from(room.occupied_seats) == 1)
    );
    http.close().await
}

#[tokio::test]
async fn discovery_rejects_queries_and_duplicate_sensitive_headers() -> Result<()> {
    // Given a live reader.
    let mut http = Http::new().await?;
    let reader = http.fixture.guest().await?;
    // When query parameters or ambiguous cookies reach the route.
    let query = http
        .get(Some(&reader), "/api/v1/rooms?password=forbidden")
        .await?;
    let duplicate = http.request("GET /api/v1/rooms HTTP/1.1\r\nHost: localhost\r\nCookie: a=b\r\nCookie: c=d\r\nConnection: close\r\n\r\n").await?;
    // Then strict read policy rejects both before returning room data.
    assert_eq!(query.status, 400);
    assert_eq!(duplicate.status, 400);
    http.close().await
}

#[tokio::test]
async fn discovery_fails_instead_of_copying_metadata_when_actor_inbox_is_full() -> Result<()> {
    use futures_util::FutureExt;
    use openholdem_backend::ws::{actor::RoomActor, clock::TokioClock, nlhe::NlheGame};
    // Given an attached actor whose bounded inbox cannot accept a public read.
    let mut http = Http::new().await?;
    let owner = http.fixture.guest().await?;
    let reader = http.fixture.guest().await?;
    let room = http
        .fixture
        .registry
        .create(
            http.fixture.context(&owner),
            rooms::creation("Busy actor", 6)?,
        )
        .await?;
    let (actor, handle, _settlements) = RoomActor::attach(
        &room.handle,
        |settings, grants| NlheGame::new(settings, grants, None),
        std::sync::Arc::new(TokioClock),
    )?;
    for _ in 0..256 {
        assert!(handle.start(&room.handle).now_or_never().is_none());
    }
    // When a live unseated principal requests discovery.
    let reply = http.get(Some(&reader), "/api/v1/rooms").await?;
    // Then the route fails closed, without inventing a waiting-phase summary.
    assert_eq!(reply.status, 503);
    assert!(matches!(
        reply.body,
        openholdem_backend::protocol::dto::rest::RestResponse::Error {
            error: ProtocolError::Internal {},
            ..
        }
    ));
    drop(actor);
    http.close().await
}
