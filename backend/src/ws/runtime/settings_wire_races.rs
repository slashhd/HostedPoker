use super::settings_wire_fixture::{BOUND, Fixture, Result, guest};
use crate::protocol::{
    errors::ProtocolError,
    events::{CommandStatus, ServerMessage},
};
use futures_util::{SinkExt, StreamExt};
use std::sync::atomic::Ordering;
use tokio_tungstenite::tungstenite::Message;

pub(super) fn accepted(message: ServerMessage, id: u128, expected: u64) {
    assert!(
        matches!(message, ServerMessage::CommandResult { command_id, revision, status: CommandStatus::Accepted {}, .. }
        if *command_id.0.as_uuid() == uuid::Uuid::from_u128(id) && revision.0.value() == expected)
    );
    drop(message);
}

pub(super) async fn close_rebind(fixture: &mut Fixture) -> Result {
    fixture.command("update_settings", 20).await?;
    fixture.entered().await?;
    assert_eq!(fixture.registry.jobs.available_permits(), 127);
    fixture.command("close", 21).await?;
    accepted(fixture.receive().await?, 21, 1);
    assert!(
        matches!(fixture.receive().await?, ServerMessage::CommandResult { command_id, revision,
        status: CommandStatus::Rejected { error: ProtocolError::RoomUnavailable {} }, .. }
        if *command_id.0.as_uuid() == uuid::Uuid::from_u128(20) && revision.0.value() == 1)
    );
    assert!(
        matches!(fixture.receive().await?, ServerMessage::RoomClosed { revision, .. } if revision.0.value() == 1)
    );
    assert!(!fixture.probe.released.load(Ordering::Acquire));
    assert_eq!(fixture.registry.jobs.available_permits(), 127);
    assert_eq!(
        fixture
            .owner
            .as_ref()
            .ok_or("owner")?
            .lock()?
            .entries
            .first()
            .ok_or("entry")?
            .settings_slot
            .available_permits(),
        0
    );
    fixture.room = fixture.create().await?;
    fixture.command("subscribe_room", 22).await?;
    assert!(
        matches!(fixture.receive().await?, ServerMessage::RoomSnapshot { snapshot, .. } if snapshot.room_id.0 == fixture.room.room_id && snapshot.revision.0.value() == 0)
    );
    accepted(fixture.receive().await?, 22, 0);
    fixture.probe.release();
    tokio::time::timeout(BOUND, fixture.probe.finished()).await?;
    fixture.command("request_snapshot", 23).await?;
    assert!(
        matches!(fixture.receive().await?, ServerMessage::RoomSnapshot { snapshot, .. } if snapshot.room_id.0 == fixture.room.room_id && snapshot.revision.0.value() == 0)
    );
    accepted(fixture.receive().await?, 23, 0);
    assert_eq!(fixture.registry.jobs.available_permits(), 128);
    Ok(())
}

pub(super) async fn busy_reads(fixture: &mut Fixture) -> Result {
    fixture.command("update_settings", 20).await?;
    fixture.entered().await?;
    fixture.command("update_settings", 21).await?;
    assert!(matches!(
        fixture.receive().await?,
        ServerMessage::Error {
            error: ProtocolError::RateLimited {},
            ..
        }
    ));
    fixture.command("request_snapshot", 22).await?;
    assert!(
        matches!(fixture.receive().await?, ServerMessage::RoomSnapshot { snapshot, .. } if snapshot.revision.0.value() == 0)
    );
    accepted(fixture.receive().await?, 22, 0);
    let socket = fixture.socket.as_mut().ok_or("socket")?;
    socket.send(Message::Ping(vec![1, 2, 3].into())).await?;
    let frame = tokio::time::timeout(BOUND, socket.next())
        .await?
        .ok_or("pong missing")??;
    assert!(matches!(frame, Message::Pong(bytes) if bytes.as_ref() == [1, 2, 3]));
    assert!(matches!(
        crate::chip_service::SolverWork::acquire(),
        Err(crate::chip_service::ChipServiceError::Busy)
    ));
    assert!(!fixture.probe.released.load(Ordering::Acquire));
    fixture.probe.release();
    accepted(fixture.receive().await?, 20, 1);
    Ok(())
}

pub(super) async fn join(fixture: &mut Fixture) -> Result {
    fixture.command("update_settings", 20).await?;
    fixture.entered().await?;
    let token = guest(&fixture.auth).await?;
    let joined = fixture
        .service
        .join(
            crate::ws::admission::AdmissionContext {
                token,
                address: "127.0.0.2".parse()?,
            },
            crate::ws::admission::JoinRoom {
                target: crate::ws::admission::JoinTarget::Room(fixture.room),
                password: None,
                buy_in: None,
            },
        )
        .await?;
    assert_eq!(joined.handle.seat()?.stack.value(), 2400);
    fixture.command("start", 21).await?;
    accepted(fixture.receive().await?, 21, 2);
    fixture.command("request_snapshot", 22).await?;
    let before = match fixture.receive().await? {
        ServerMessage::RoomSnapshot { snapshot, .. } => snapshot,
        other => return Err(format!("snapshot: {other:?}").into()),
    };
    accepted(fixture.receive().await?, 22, 2);
    let member = fixture.registry.member(
        &fixture.auth.authenticate(fixture.token.clone()).await?,
        fixture.room,
    )?;
    let actor = fixture
        .owner
        .as_ref()
        .ok_or("owner")?
        .lock()?
        .entries
        .first()
        .ok_or("entry")?
        .actor
        .clone();
    let native_turn = actor
        .snapshot::<crate::ws::nlhe::NlheAdapter>(&member)
        .await?
        .turn;
    assert!(!fixture.probe.released.load(Ordering::Acquire));
    fixture.probe.release();
    assert!(
        matches!(fixture.receive().await?, ServerMessage::CommandResult { revision, status: CommandStatus::Rejected { error: ProtocolError::IllegalAction {} }, .. } if revision.0.value() == 2)
    );
    fixture.command("request_snapshot", 23).await?;
    let after = match fixture.receive().await? {
        ServerMessage::RoomSnapshot { snapshot, .. } => snapshot,
        other => return Err(format!("snapshot: {other:?}").into()),
    };
    assert_eq!(
        (after.seats, after.revision, after.settings),
        (before.seats, before.revision, before.settings)
    );
    assert_eq!(
        after.turn.map(|turn| (turn.turn_id, turn.player_id)),
        before.turn.map(|turn| (turn.turn_id, turn.player_id))
    );
    assert_eq!(
        actor
            .snapshot::<crate::ws::nlhe::NlheAdapter>(&member)
            .await?
            .turn,
        native_turn
    );
    accepted(fixture.receive().await?, 23, 2);
    Ok(())
}

pub(super) async fn deferred_close(fixture: &mut Fixture) -> Result {
    fixture.command("update_settings", 20).await?;
    fixture.entered().await?;
    let token = guest(&fixture.auth).await?;
    fixture
        .service
        .join(
            crate::ws::admission::AdmissionContext {
                token,
                address: "127.0.0.2".parse()?,
            },
            crate::ws::admission::JoinRoom {
                target: crate::ws::admission::JoinTarget::Room(fixture.room),
                password: None,
                buy_in: None,
            },
        )
        .await?;
    fixture.command("start", 21).await?;
    accepted(fixture.receive().await?, 21, 2);
    fixture.command("close", 22).await?;
    accepted(fixture.receive().await?, 22, 3);
    assert!(
        matches!(fixture.receive().await?, ServerMessage::CommandResult { command_id, revision,
        status: CommandStatus::Rejected { error: ProtocolError::RoomUnavailable {} }, .. }
        if *command_id.0.as_uuid() == uuid::Uuid::from_u128(20) && revision.0.value() == 3)
    );
    assert!(!fixture.probe.released.load(Ordering::Acquire));
    fixture.probe.release();
    fixture.command("request_snapshot", 23).await?;
    assert!(
        matches!(fixture.receive().await?, ServerMessage::RoomSnapshot { snapshot, .. } if snapshot.revision.0.value() == 3 && snapshot.turn.is_some())
    );
    accepted(fixture.receive().await?, 23, 3);
    Ok(())
}
