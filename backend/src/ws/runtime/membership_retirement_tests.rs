use super::super::{
    settings_test_probe::{Fault, Probe, Stage},
    settings_wire_fixture::{BOUND, Fixture, Result, guest, receive},
    settings_wire_races::accepted,
};
use crate::{
    protocol::{
        errors::ProtocolError,
        events::{CommandStatus, ServerMessage},
    },
    ws::nlhe::NlheAdapter,
};
use futures_util::FutureExt;
use std::{panic::AssertUnwindSafe, sync::atomic::Ordering};

#[path = "final_empty_wire_tests.rs"]
mod empty;
#[path = "membership_retirement_http.rs"]
mod http;
#[path = "membership_leave_wire_tests.rs"]
mod wire;

#[tokio::test]
async fn held_custom_settings_join_native_departure_and_two_socket_rebind_over_http_ws() -> Result {
    let _custom = super::CUSTOM.lock().await;
    for (subscribed, fault) in [(false, Fault::None), (true, Fault::Failure)] {
        let probe = Probe::new(Stage::Solver, fault);
        let mut fixture = Fixture::new(probe).await?;
        let result = tokio::time::timeout(
            BOUND * 4,
            AssertUnwindSafe(scenario(&mut fixture, subscribed)).catch_unwind(),
        )
        .await;
        let cleanup = fixture.finish().await;
        drop(fixture);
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

async fn scenario(fixture: &mut Fixture, subscribed: bool) -> Result {
    if subscribed {
        subscribe(fixture, 10, 0).await?;
    }
    fixture.extra = Some(fixture.connect().await?);
    std::mem::swap(&mut fixture.socket, &mut fixture.extra);
    subscribe(fixture, 11, 0).await?;
    std::mem::swap(&mut fixture.socket, &mut fixture.extra);
    let session = fixture.auth.authenticate(fixture.token.clone()).await?;
    let old_member = fixture.registry.member(&session, fixture.room)?;
    let actor = fixture
        .owner
        .as_ref()
        .ok_or("runtime")?
        .lock()?
        .entries
        .first()
        .ok_or("entry")?
        .actor
        .clone();
    fixture.command("update_settings", 20).await?;
    fixture.entered().await?;
    let token = guest(&fixture.auth).await?;
    http::join(fixture, &token).await?;
    let successor = fixture
        .registry
        .member(&fixture.auth.authenticate(token).await?, fixture.room)?;

    let receipt = actor.depart_between_hands(&old_member).await?;

    assert_eq!(receipt.revision.value(), 2);
    assert_eq!(receipt.admin, successor.session.principal().player_id());
    assert!(old_member.seat().is_err());
    assert!(!fixture.probe.released.load(Ordering::Acquire));
    if subscribed {
        assert!(
            matches!(fixture.receive().await?, ServerMessage::RoomUpdated { snapshot, .. }
            if snapshot.revision.0.value() == 1 && snapshot.seats.len() == 2)
        );
    }
    assert!(
        matches!(fixture.receive().await?, ServerMessage::CommandResult {
        command_id, revision, status: CommandStatus::Rejected { error: ProtocolError::IllegalAction {} }, ..
    } if *command_id.0.as_uuid() == uuid::Uuid::from_u128(20) && revision.0.value() == 1)
    );
    let remaining = actor.snapshot::<NlheAdapter>(&successor).await?;
    assert_eq!(remaining.revision.value(), 2);
    assert_eq!(successor.occupancy()?.0, 1);
    assert!(successor.seat()?.admin);
    fixture.room = fixture.create().await?;
    subscribe(fixture, 22, 0).await?;
    std::mem::swap(&mut fixture.socket, &mut fixture.extra);
    fixture.command("subscribe_room", 23).await?;
    assert!(
        matches!(fixture.receive().await?, ServerMessage::RoomUpdated { snapshot, .. }
        if snapshot.revision.0.value() == 1 && snapshot.seats.len() == 2)
    );
    assert!(
        matches!(fixture.receive().await?, ServerMessage::RoomSnapshot { snapshot, .. }
        if snapshot.room_id.0 == fixture.room.room_id && snapshot.revision.0.value() == 0)
    );
    accepted(fixture.receive().await?, 23, 0);
    fixture.probe.release();
    tokio::time::timeout(BOUND, fixture.probe.finished()).await?;
    fixture.command("request_snapshot", 24).await?;
    assert!(
        matches!(fixture.receive().await?, ServerMessage::RoomSnapshot { snapshot, .. }
        if snapshot.room_id.0 == fixture.room.room_id && snapshot.revision.0.value() == 0)
    );
    accepted(fixture.receive().await?, 24, 0);
    std::mem::swap(&mut fixture.socket, &mut fixture.extra);
    fixture.command("request_snapshot", 25).await?;
    assert!(
        matches!(receive(fixture.socket.as_mut().ok_or("requester")?).await?, ServerMessage::RoomSnapshot { snapshot, .. }
        if snapshot.room_id.0 == fixture.room.room_id && snapshot.revision.0.value() == 0)
    );
    accepted(fixture.receive().await?, 25, 0);
    println!(
        "HTTP create/join; native departure revision 2; settings 20 rejected at revision 1; two sockets rebound; late {fault:?}",
        fault = fixture.probe.fault
    );
    Ok(())
}

async fn subscribe(fixture: &mut Fixture, id: u128, revision: u64) -> Result {
    fixture.command("subscribe_room", id).await?;
    assert!(
        matches!(fixture.receive().await?, ServerMessage::RoomSnapshot { snapshot, .. }
        if snapshot.room_id.0 == fixture.room.room_id && snapshot.revision.0.value() == revision)
    );
    accepted(fixture.receive().await?, id, revision);
    Ok(())
}
