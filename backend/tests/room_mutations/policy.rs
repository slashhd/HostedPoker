use super::{
    http::{Http, Result},
    mutations::{creation, identity, join},
};
use serde_json::json;

#[tokio::test]
async fn checked_settings_reject_invalid_values_without_publishing_rooms() -> Result<()> {
    // Given creation inputs whose individual DTO fields parse but domain constraints fail.
    let mut http = Http::new().await?;
    let owner = http.fixture.guest().await?;
    for (pointer, value) in [
        ("/settings/name", json!("")),
        ("/settings/smallBlind", json!("100")),
        ("/settings/startingStack", json!("500")),
        ("/settings/chipMode", json!({"type":"numeric"})),
    ] {
        let mut body = creation("Invalid settings");
        *body.pointer_mut(pointer).ok_or("settings field")? = value;
        // When checked creation crosses the HTTP boundary.
        let reply = http
            .post(&owner, ("/api/v1/rooms", &body.to_string()))
            .await?;
        // Then no partially configured actor or fake admission is published.
        assert_eq!(reply.status, 400);
        assert!(matches!(
            reply.body,
            openholdem_backend::protocol::dto::rest::RestResponse::Error {
                error: openholdem_backend::protocol::errors::ProtocolError::InvalidSettings {},
                ..
            }
        ));
    }
    assert_eq!(
        http.get(Some(&owner), "/api/v1/rooms")
            .await?
            .snapshot()?
            .rooms
            .len(),
        0
    );
    http.close().await
}

#[tokio::test]
async fn code_and_id_share_password_failure_budget() -> Result<()> {
    // Given a protected room and a principal exhausting the existing password budget.
    let mut http = Http::new().await?;
    let owner = http.fixture.guest().await?;
    let guest = http.fixture.guest().await?;
    let mut body = creation("Rate protected");
    *body.get_mut("password").ok_or("password")? = json!("room password");
    let room = identity(
        http.post(&owner, ("/api/v1/rooms", &body.to_string()))
            .await?,
    )?;
    let code = http
        .get(Some(&guest), "/api/v1/rooms")
        .await?
        .snapshot()?
        .rooms
        .first()
        .ok_or("room")?
        .code
        .clone();
    let code_body = join(&code, true).to_string();
    // When code and ID selectors alternate missing-password failures.
    for index in 0..10 {
        let (path, body) = if index % 2 == 0 {
            ("/api/v1/rooms/join-by-code".to_owned(), code_body.clone())
        } else {
            (
                format!("/api/v1/rooms/{}/join", room.room_id),
                join(&room.room_id.to_string(), false).to_string(),
            )
        };
        assert_eq!(http.post(&guest, (&path, &body)).await?.status, 403);
    }
    let mut correct = join(&code, true);
    *correct.get_mut("password").ok_or("password")? = json!("room password");
    // Then even the correct password cannot bypass that shared rate limit.
    let reply = http
        .post(&guest, ("/api/v1/rooms/join-by-code", &correct.to_string()))
        .await?;
    assert_eq!(reply.status, 429);
    assert_eq!(
        u32::from(
            http.get(Some(&owner), "/api/v1/rooms")
                .await?
                .snapshot()?
                .rooms
                .first()
                .ok_or("room")?
                .occupied_seats
        ),
        1
    );
    http.close().await
}

#[tokio::test]
async fn invalid_buyin_and_unknown_selectors_never_grant_membership() -> Result<()> {
    // Given an automatic room and an unrelated live principal.
    let mut http = Http::new().await?;
    let owner = http.fixture.guest().await?;
    let guest = http.fixture.guest().await?;
    let room = identity(
        http.post(&owner, ("/api/v1/rooms", &creation("Bounds").to_string()))
            .await?,
    )?;
    let path = format!("/api/v1/rooms/{}/join", room.room_id);
    let mut body = join(&room.room_id.to_string(), false);
    *body.get_mut("buyIn").ok_or("buy in")? = json!("999");
    // When a syntactically valid but out-of-bounds buy-in is admitted.
    assert_eq!(
        http.post(&guest, (&path, &body.to_string())).await?.status,
        400
    );
    let absent = "00000000-0000-0000-0000-000000000099";
    assert_eq!(
        http.post(
            &guest,
            (
                &format!("/api/v1/rooms/{absent}/join"),
                &join(absent, false).to_string()
            )
        )
        .await?
        .status,
        404
    );
    assert_eq!(
        http.post(
            &guest,
            (
                "/api/v1/rooms/join-by-code",
                &join("AAAAAAAA", true).to_string()
            )
        )
        .await?
        .status,
        404
    );
    // Then the first valid join still receives exactly one full starting grant.
    *body.get_mut("buyIn").ok_or("buy in")? = json!("2000");
    assert_eq!(
        identity(http.post(&guest, (&path, &body.to_string())).await?)?,
        room
    );
    http.close().await
}
