use super::{Result, observations};
use crate::{http::Http, support::Table, wire::require};
use openholdem_backend::{
    auth::AuthError,
    engine::ids::RoomId,
    protocol::dto::views::{Phase, RoomSnapshot},
    ws::{commands::ActorError, nlhe::NlheAdapter},
};

pub async fn denied(table: &mut Table, failed: &[RoomSnapshot]) -> Result {
    let before = table
        .handle
        .snapshot::<NlheAdapter>(table.member(0)?)
        .await?;
    require(
        matches!(
            table.handle.resume(table.member(1)?).await,
            Err(ActorError::Forbidden)
        ),
        "nonadmin native Resume Forbidden",
    )?;
    let unchanged = table
        .handle
        .snapshot::<NlheAdapter>(table.member(0)?)
        .await?;
    require(
        unchanged.revision == failed.first().ok_or("Failed")?.revision.0
            && unchanged.phase == Phase::PersistenceFailed {}
            && unchanged.settling
            && unchanged.turn == before.turn
            && unchanged.view == before.view,
        "denied Resume preserves Failed revision, data and eligibility before good admin retry",
    )?;
    empty(table)
}

pub async fn ordinary_closed(table: &mut Table, views: &[RoomSnapshot]) -> Result {
    require(
        matches!(
            table.handle.resume(table.member(0)?).await,
            Err(ActorError::Closed)
        ),
        "ordinary pending Resume under Close is Closed",
    )?;
    unchanged(table, views).await
}

pub async fn unchanged(table: &mut Table, views: &[RoomSnapshot]) -> Result {
    let native = table
        .handle
        .snapshot::<NlheAdapter>(table.member(0)?)
        .await?;
    require(
        native.revision == views.first().ok_or("stable view")?.revision.0,
        "rejected control does not increment revision",
    )?;
    empty(table)
}

pub fn empty(table: &mut Table) -> Result {
    require(
        matches!(
            table.settlements.try_recv(),
            Err(tokio::sync::mpsc::error::TryRecvError::Empty)
        ),
        "no extra request queued by rejection or accepted retry",
    )
}

pub fn revision_next(before: &[RoomSnapshot], after: &[RoomSnapshot]) -> Result {
    for (before, after) in before.iter().zip(after) {
        require(
            after.revision.0 == before.revision.0.checked_next()?,
            "one checked transition revision",
        )?;
    }
    Ok(())
}

pub async fn held(http: &Http, table: &Table) -> Result {
    let other = RoomId::from_uuid(uuid::Uuid::from_u128(90));
    for (member, token) in table.members.iter().zip(&table.tokens) {
        require(
            member.seat().is_ok(),
            "membership retained until exact success",
        )?;
        require(
            matches!(
                http.fixture
                    .service
                    .reserve_seat(token.clone(), other)
                    .await,
                Err(AuthError::Seated)
            ),
            "failed/retried pending retains server-wide seat fence",
        )?;
    }
    Ok(())
}

pub async fn stable(http: &Http, table: &Table, views: &[RoomSnapshot]) -> Result {
    observations::coherent(http, table, views.first().ok_or("stable view")?).await?;
    held(http, table).await
}

pub async fn released(http: &Http, table: &Table) -> Result {
    let other = RoomId::from_uuid(uuid::Uuid::from_u128(91));
    for token in &table.tokens {
        drop(
            http.fixture
                .service
                .reserve_seat(token.clone(), other)
                .await?,
        );
    }
    let (status, raw) = http.get(Some(table.token(0)?), "/api/v1/rooms").await?;
    let listing = crate::http::snapshot(status, serde_json::from_str(&raw)?)?;
    require(
        listing.rooms.len() == 1
            && listing
                .rooms
                .iter()
                .all(|room| room.phase == Phase::Closed {} && u32::from(room.occupied_seats) == 0),
        "manual Table attachment may remain listed Closed/0 until fixture drop; not Runtime removal",
    )
}
