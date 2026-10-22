use super::{
    http::{Http, Reply, Result},
    rooms,
};
use openholdem_backend::{
    protocol::dto::rest::RestResponse,
    ws::{
        RoomIdentity,
        admission::{JoinRoom, JoinTarget},
    },
};
use serde_json::{Value, json};

pub fn creation(name: &str) -> Value {
    json!({"type":"create_room","protocolVersion":1,"commandId":"00000000-0000-0000-0000-000000000001","password":null,
        "settings":{"name":name,"seats":2,"smallBlind":"10","bigBlind":"20","startingStack":"2000","minBuyIn":"1000","maxBuyIn":"10000","timer":{"type":"seconds30"},"chipMode":{"type":"automatic"},"visualsEnabled":true}})
}

pub fn identity(reply: Reply) -> Result<RoomIdentity> {
    assert_eq!(reply.status, 200, "{}", reply.raw);
    match reply.body {
        RestResponse::JoinedRoom {
            room_id,
            incarnation_id,
            ..
        } => Ok(RoomIdentity {
            room_id: room_id.0,
            incarnation_id: incarnation_id.0,
        }),
        other => Err(format!("expected admission, got {other:?}").into()),
    }
}

pub fn join(target: &str, code: bool) -> Value {
    if code {
        json!({"type":"join_by_code","protocolVersion":1,"commandId":"00000000-0000-0000-0000-000000000002","password":null,"buyIn":"2000","code":target})
    } else {
        json!({"type":"join_room","protocolVersion":1,"commandId":"00000000-0000-0000-0000-000000000002","password":null,"buyIn":"2000","roomId":target})
    }
}

pub async fn creation_discovery_and_live_counts_follow_actor_state() -> Result<()> {
    // Given registered and guest creators sharing one HTTP/actor/database authority.
    let mut http = Http::new().await?;
    let registered = http.fixture.register("MutationOwner").await?;
    let guest = http.fixture.guest().await?;
    let joining = http.fixture.guest().await?;
    let first = identity(
        http.post(
            &registered,
            ("/api/v1/rooms", &creation("First").to_string()),
        )
        .await?,
    )?;
    let second = identity(
        http.post(&guest, ("/api/v1/rooms", &creation("Second").to_string()))
            .await?,
    )?;
    assert_ne!(first, second);
    // When a third principal joins by ID, then repeats that admission.
    let path = format!("/api/v1/rooms/{}/join", first.room_id);
    let body = join(&first.room_id.to_string(), false).to_string();
    assert_eq!(identity(http.post(&joining, (&path, &body)).await?)?, first);
    assert_eq!(identity(http.post(&joining, (&path, &body)).await?)?, first);
    // Then actor-backed discovery separates counts and rejoin grants no second stack.
    let snapshot = http
        .get(Some(&joining), "/api/v1/rooms")
        .await?
        .snapshot()?;
    for (identity, count) in [(first, 2), (second, 1)] {
        let summary = snapshot
            .rooms
            .iter()
            .find(|room| room.room_id.0 == identity.room_id)
            .ok_or("room")?;
        assert_eq!(u32::from(summary.occupied_seats), count);
    }
    let rejoin = http
        .rooms
        .join(http.fixture.context(&joining), rooms::join(first))
        .await?;
    assert!(!rejoin.granted);
    assert_eq!(rejoin.handle.seat()?.stack.value(), 2000);
    assert_eq!(rejoin.handle.occupancy()?.1.value(), 4000);
    let foreign = http
        .post(
            &joining,
            (
                &format!("/api/v1/rooms/{}/join", second.room_id),
                &join(&second.room_id.to_string(), false).to_string(),
            ),
        )
        .await?;
    assert_eq!(foreign.status, 409);
    http.close().await
}

pub async fn code_join_does_not_bypass_password_or_capacity() -> Result<()> {
    // Given a protected two-seat actor and three authenticated principals.
    let mut http = Http::new().await?;
    let owner = http.fixture.guest().await?;
    let guest = http.fixture.guest().await?;
    let extra = http.fixture.guest().await?;
    let mut body = creation("Locked");
    *body.get_mut("password").ok_or("password")? = json!("room password");
    let room = identity(
        http.post(&owner, ("/api/v1/rooms", &body.to_string()))
            .await?,
    )?;
    let snapshot = http.get(Some(&guest), "/api/v1/rooms").await?.snapshot()?;
    let summary = snapshot.rooms.first().ok_or("summary")?;
    assert!(summary.locked);
    let mut body = join(&summary.code, true);
    // When code admission omits or supplies a wrong password.
    for password in [Value::Null, json!("wrong password")] {
        *body.get_mut("password").ok_or("password")? = password;
        let denied = http
            .post(&guest, ("/api/v1/rooms/join-by-code", &body.to_string()))
            .await?;
        assert_eq!(denied.status, 403);
        assert!(!denied.raw.contains("password\""));
    }
    *body.get_mut("password").ok_or("password")? = json!("room password");
    assert_eq!(
        identity(
            http.post(&guest, ("/api/v1/rooms/join-by-code", &body.to_string()))
                .await?
        )?,
        room
    );
    // Then a correct password cannot exceed capacity, including by ID.
    for (path, mut payload) in [
        ("/api/v1/rooms/join-by-code".to_owned(), body),
        (
            format!("/api/v1/rooms/{}/join", room.room_id),
            join(&room.room_id.to_string(), false),
        ),
    ] {
        *payload.get_mut("password").ok_or("password")? = json!("room password");
        let denied = http.post(&extra, (&path, &payload.to_string())).await?;
        assert_eq!(denied.status, 409);
        assert!(matches!(
            denied.body,
            RestResponse::Error {
                error: openholdem_backend::protocol::errors::ProtocolError::RoomFull {},
                ..
            }
        ));
    }
    http.close().await
}

#[tokio::test]
async fn custom_and_numeric_creation_preserve_exact_checked_settings() -> Result<()> {
    // Given custom physical and custom numeric intent with exact zero-unit inventory.
    let mut http = Http::new().await?;
    for visuals in [true, false] {
        let owner = http.fixture.guest().await?;
        let mut body = creation("Custom");
        *body.pointer_mut("/settings/chipMode").ok_or("chip mode")? = json!({"type":"custom","startingInventory":[{"denomination":"1","count":0},{"denomination":"25","count":4},{"denomination":"100","count":19}]});
        *body
            .pointer_mut("/settings/visualsEnabled")
            .ok_or("visuals")? = json!(visuals);
        // When the real HTTP route creates and attaches the actor.
        let room = identity(
            http.post(&owner, ("/api/v1/rooms", &body.to_string()))
                .await?,
        )?;
        let admission = http
            .rooms
            .join(
                http.fixture.context(&owner),
                JoinRoom {
                    target: JoinTarget::Id(room.room_id),
                    password: None,
                    buy_in: None,
                },
            )
            .await?;
        // Then exact custom grants survive the actor path without a reset.
        assert!(!admission.granted);
        assert_eq!(admission.handle.settings()?.bounds().minimum.value(), 2000);
        let seat = admission.handle.seat()?;
        match seat.inventory {
            Some(inventory) => {
                assert!(visuals);
                assert_eq!(inventory.counts(), &[0, 4, 19]);
            }
            None => assert!(!visuals),
        }
    }
    let owner = http.fixture.guest().await?;
    let mut body = creation("Numeric");
    *body.pointer_mut("/settings/chipMode").ok_or("chip mode")? = json!({"type":"numeric"});
    *body
        .pointer_mut("/settings/visualsEnabled")
        .ok_or("visuals")? = json!(false);
    let room = identity(
        http.post(&owner, ("/api/v1/rooms", &body.to_string()))
            .await?,
    )?;
    let summary = http
        .get(Some(&owner), "/api/v1/rooms")
        .await?
        .snapshot()?
        .rooms
        .into_iter()
        .find(|summary| summary.room_id.0 == room.room_id)
        .ok_or("numeric room")?;
    assert!(matches!(
        summary.settings.chip_mode,
        openholdem_backend::protocol::dto::settings::ChipMode::Numeric {}
    ));
    http.close().await
}
