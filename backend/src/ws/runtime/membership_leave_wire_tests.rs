use super::{BOUND, Fault, Fixture, Probe, Result, Stage, accepted, guest, http, subscribe};
use crate::protocol::{
    errors::ProtocolError,
    events::{CommandStatus, ServerMessage},
};
use futures_util::FutureExt;
use std::panic::AssertUnwindSafe;

#[tokio::test]
async fn wire_leave_resolves_held_settings_before_ack_and_two_socket_new_room_rebind() -> Result {
    let _custom = super::super::CUSTOM.lock().await;
    for fault in [Fault::None, Fault::Failure] {
        let mut f = Fixture::new(Probe::new(Stage::Solver, fault)).await?;
        let result =
            tokio::time::timeout(BOUND * 4, AssertUnwindSafe(scenario(&mut f)).catch_unwind())
                .await;
        let cleanup = f.finish().await;
        drop(f);
        match result {
            Ok(Ok(result)) => {
                cleanup?;
                result?;
            }
            Ok(Err(panic)) => {
                drop(cleanup);
                std::panic::resume_unwind(panic);
            }
            Err(error) => {
                cleanup?;
                return Err(error.into());
            }
        }
    }
    Ok(())
}

async fn scenario(f: &mut Fixture) -> Result {
    f.extra = Some(f.connect().await?);
    std::mem::swap(&mut f.socket, &mut f.extra);
    subscribe(f, 10, 0).await?;
    std::mem::swap(&mut f.socket, &mut f.extra);
    f.command("update_settings", 20).await?;
    f.entered().await?;
    let token = guest(&f.auth).await?;
    http::join(f, &token).await?;
    let old = f
        .registry
        .member(&f.auth.authenticate(f.token.clone()).await?, f.room)?;

    f.command("leave_room", 21).await?;

    assert!(matches!(f.receive().await?, ServerMessage::CommandResult {
        command_id, revision, status: CommandStatus::Rejected { error: ProtocolError::IllegalAction {} }, ..
    } if *command_id.0.as_uuid() == uuid::Uuid::from_u128(20) && revision.0.value() == 1));
    accepted(f.receive().await?, 21, 2);
    assert!(old.seat().is_err());
    let successor = f
        .registry
        .member(&f.auth.authenticate(token).await?, f.room)?;
    assert!(successor.seat()?.admin);
    assert_eq!(successor.occupancy()?.0, 1);
    f.room = f.create().await?;
    subscribe(f, 22, 0).await?;
    std::mem::swap(&mut f.socket, &mut f.extra);
    f.command("subscribe_room", 23).await?;
    assert!(
        matches!(f.receive().await?, ServerMessage::RoomUpdated { snapshot, .. }
        if snapshot.revision.0.value() == 1 && snapshot.seats.len() == 2)
    );
    assert!(
        matches!(f.receive().await?, ServerMessage::RoomSnapshot { snapshot, .. }
        if snapshot.room_id.0 == f.room.room_id && snapshot.revision.0.value() == 0)
    );
    accepted(f.receive().await?, 23, 0);
    f.probe.release();
    tokio::time::timeout(BOUND, f.probe.finished()).await?;
    for id in [24, 25] {
        f.command("request_snapshot", id).await?;
        assert!(
            matches!(f.receive().await?, ServerMessage::RoomSnapshot { snapshot, .. }
            if snapshot.room_id.0 == f.room.room_id && snapshot.revision.0.value() == 0)
        );
        accepted(f.receive().await?, id, 0);
        std::mem::swap(&mut f.socket, &mut f.extra);
    }
    println!(
        "HTTP create/join; settings 20 Rejected at 1; leave 21 Accepted at 2; two sockets rebound; late {:?}; owned teardown",
        f.probe.fault
    );
    Ok(())
}
