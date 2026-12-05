use super::{Fixture, Result, exercise, observe};
use openholdem_backend::{
    engine::money::ChipAmount,
    protocol::{
        dto::{
            rest::RestResponse,
            views::{Phase, SeatStatus},
        },
        errors::ProtocolError,
        events::{ChangeKind, CommandStatus, ServerMessage},
    },
};
use serde_json::json;

#[path = "rejoin_setup.rs"]
mod setup;

#[tokio::test]
async fn full_room_rejoin_recovers_failure_after_final_pending_leave() -> Result {
    exercise(|f| Box::pin(recover(f, false))).await
}

#[tokio::test]
async fn full_room_rejoin_recovers_failure_before_final_leave() -> Result {
    exercise(|f| Box::pin(recover(f, true))).await
}

async fn recover(f: &mut Fixture, failed: bool) -> Result {
    setup::full_room(f).await?;
    f.command(0, json!({"type":"start"})).await?;
    f.command(0, json!({"type":"leave_room"})).await?;
    let mut receipt = Some(f.receipt().await?);
    let outcome = receipt.as_ref().ok_or("receipt")?.outcome().clone();
    if failed {
        assert!(receipt.take().ok_or("receipt")?.fail());
        failure(f, 1).await?;
    }
    let before = observe(f, 1).await?;
    let occupancy = f.table.as_ref().ok_or("table")?.member(1)?.occupancy()?;
    assert_eq!(occupancy, (2, ChipAmount::new(4_000)?));
    assert!(
        before
            .view
            .seats
            .iter()
            .all(|seat| seat.inventory.is_some())
    );
    let (left, _) = f.command(1, json!({"type":"leave_room"})).await?;
    f.send(1, json!({"type":"resume"})).await?;
    assert!(matches!(
        super::super::fixture::receive(f.sockets.get_mut(1).ok_or("socket")?).await?,
        ServerMessage::Error {
            error: ProtocolError::Forbidden {},
            ..
        }
    ));

    let foreign = f.http.fixture.guest().await?;
    let mut request = crate::rooms::join(f.identity()?);
    request.password = Some(openholdem_backend::auth::Password::room(setup::PASSWORD)?);
    assert!(matches!(
        f.http
            .fixture
            .registry
            .join(f.http.fixture.context(&foreign), request)
            .await,
        Err(openholdem_backend::ws::admission::AdmissionError::Full)
    ));
    let token = f.tokens.get(1).ok_or("token")?;
    for password in [None, Some("incorrect password")] {
        let (status, _) = setup::join_request(f, token, password).await?;
        assert_eq!(status, 403);
    }
    let foreign_room = crate::rooms::creation("Foreign room", 2)?;
    assert!(matches!(
        f.http
            .fixture
            .registry
            .create(f.http.fixture.context(token), foreign_room)
            .await,
        Err(openholdem_backend::ws::admission::AdmissionError::Auth(
            openholdem_backend::auth::AuthError::Seated
        ))
    ));

    // The real HTTP rejoin must reuse a retained seat even with an oversized requested buy-in.
    rejoin(f, 1).await?;
    f.sockets
        .push(crate::socket::connect(f.http.address, f.tokens.get(1).ok_or("token")?).await?);
    let (revision, publication) = f.command(2, json!({"type":"subscribe_room"})).await?;
    assert_eq!(revision, left.checked_next()?);
    let joined = publication.ok_or("rejoined snapshot")?;
    assert_eq!(joined.admin_id, joined.recipient.player_id);
    let after = observe(f, 1).await?;
    assert_eq!(after.view, before.view);
    assert_eq!(after.turn, before.turn);
    assert_eq!(
        f.table.as_ref().ok_or("table")?.member(1)?.occupancy()?,
        occupancy
    );
    rejoin(f, 1).await?;
    assert_eq!(f.snapshot(2).await?.revision.0, revision);

    // A second retained member recovers without taking the current administrator's authority.
    rejoin(f, 0).await?;
    f.sockets
        .push(crate::socket::connect(f.http.address, f.tokens.first().ok_or("token")?).await?);
    let (_, second) = f.command(3, json!({"type":"subscribe_room"})).await?;
    assert_eq!(second.ok_or("second rejoin")?.admin_id, joined.admin_id);
    let id = f.send(3, json!({"type":"resume"})).await?;
    assert!(
        matches!(super::super::fixture::receive(f.sockets.get_mut(3).ok_or("socket")?).await?,
        ServerMessage::CommandResult { command_id, status: CommandStatus::Rejected {
            error: ProtocolError::Forbidden {} }, .. } if *command_id.0.as_uuid() == id)
    );
    f.command(3, json!({"type":"leave_room"})).await?;
    if let Some(receipt) = receipt {
        assert!(receipt.fail());
        failure(f, 2).await?;
    }
    f.command(2, json!({"type":"resume"})).await?;
    let retry = f.receipt().await?;
    assert_eq!(retry.outcome(), &outcome);
    assert_eq!(observe(f, 1).await?.view, before.view);
    committed_recovery(f, retry).await
}

async fn committed_recovery(
    f: &mut Fixture,
    retry: openholdem_backend::ws::settlement_port::SettlementRequest,
) -> Result {
    let player = f.table.as_ref().ok_or("table")?.player(1)?;
    let expected = retry
        .outcome()
        .results()
        .iter()
        .find(|result| result.player_id() == player)
        .ok_or("frozen result")?
        .end_stack();
    let identity = retry.outcome().identity();
    assert!(retry.acknowledge(identity));
    let committed = loop {
        if let ServerMessage::RoomUpdated {
            change_kind: ChangeKind::HandCompleted,
            snapshot,
            ..
        } = super::super::fixture::receive(f.sockets.get_mut(2).ok_or("socket")?).await?
        {
            break snapshot;
        }
    };
    assert_eq!(committed.seats.len(), 1);
    let seat = committed.seats.first().ok_or("retained seat")?;
    assert_eq!(seat.player_id.0, player);
    assert_eq!(seat.stack.0, expected);
    assert_eq!(seat.status, SeatStatus::SittingOut {});
    assert_eq!(
        f.table.as_ref().ok_or("table")?.member(1)?.occupancy()?,
        (1, expected)
    );
    let settled = observe(f, 1).await?;
    assert!(settled.view.last_result.is_some());
    rejoin(f, 1).await?;
    assert_eq!(observe(f, 1).await?.view, settled.view);
    f.command(2, json!({"type":"resume"})).await?;
    assert_eq!(observe(f, 1).await?.view, settled.view);
    assert!(
        f.table
            .as_mut()
            .ok_or("table")?
            .settlements
            .try_recv()
            .is_err()
    );
    Ok(())
}

async fn failure(f: &mut Fixture, index: usize) -> Result {
    loop {
        if let ServerMessage::RoomUpdated { snapshot, .. } =
            super::super::fixture::receive(f.sockets.get_mut(index).ok_or("socket")?).await?
            && matches!(snapshot.phase, Phase::PersistenceFailed {})
        {
            return Ok(());
        }
    }
}

async fn rejoin(f: &Fixture, index: usize) -> Result {
    let token = f.tokens.get(index).ok_or("token")?;
    let room = f.identity()?;
    let (status, reply) = setup::join_request(f, token, Some(setup::PASSWORD)).await?;
    assert_eq!(status, 200, "{reply}");
    assert!(matches!(serde_json::from_str::<RestResponse>(&reply)?,
        RestResponse::JoinedRoom { room_id, incarnation_id, .. }
            if room_id.0 == room.room_id && incarnation_id.0 == room.incarnation_id));
    Ok(())
}
