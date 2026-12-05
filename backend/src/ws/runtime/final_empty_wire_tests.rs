use super::{BOUND, Fault, Fixture, Probe, Result, Stage, accepted, http, subscribe};
use crate::{
    protocol::{
        errors::ProtocolError,
        events::{CommandStatus, ServerMessage},
    },
    ws::{commands::ActorError, nlhe::NlheAdapter, ownership::OwnerState},
};
use futures_util::FutureExt;
use std::{panic::AssertUnwindSafe, time::Duration};

#[tokio::test]
async fn final_wire_leave_drains_settings_then_grace_removes_room_and_reused_code_survives()
-> Result {
    let _custom = super::super::CUSTOM.lock().await;
    for fault in [Fault::None, Fault::Failure] {
        exercise(fault, |f| Box::pin(scenario(f))).await?;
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
    let session = f.auth.authenticate(f.token.clone()).await?;
    let old = f.registry.member(&session, f.room)?;
    let actor = f
        .owner
        .as_ref()
        .ok_or("runtime")?
        .lock()?
        .entries
        .first()
        .ok_or("entry")?
        .actor
        .clone();
    let code = old.code()?.to_owned();
    let old_identity = f.room;
    let start = tokio::time::Instant::now();
    f.command("leave_room", 21).await?;
    assert!(matches!(receive(f).await?, ServerMessage::CommandResult {
        command_id, revision, status: CommandStatus::Rejected { error: ProtocolError::RoomUnavailable {} }, ..
    } if *command_id.0.as_uuid() == uuid::Uuid::from_u128(20) && revision.0.value() == 0));
    accepted(receive(f).await?, 21, 1);
    assert_eq!(old.occupancy()?.0, 0);
    assert!(old.seat().is_err());
    assert!(matches!(
        actor.snapshot::<NlheAdapter>(&old).await,
        Err(ActorError::Forbidden)
    ));
    tokio::time::advance(Duration::from_secs(29)).await;
    assert!(matches!(
        actor.snapshot::<NlheAdapter>(&old).await,
        Err(ActorError::Forbidden)
    ));
    assert_eq!(f.registry.room_count(&session)?, 1);
    assert_eq!(tokio::time::Instant::now(), start + Duration::from_secs(29));
    for id in [26, 27] {
        f.command("request_snapshot", id).await?;
        assert!(matches!(
            receive(f).await?,
            ServerMessage::Error {
                error: ProtocolError::Forbidden {},
                ..
            }
        ));
        std::mem::swap(&mut f.socket, &mut f.extra);
    }
    tokio::time::advance(Duration::from_secs(2)).await;
    let owner = f.owner.as_ref().ok_or("runtime")?;
    std::future::poll_fn(|cx| match owner.lock() {
        Ok(mut state) => state.tasks.poll_join_next(cx).map(Ok),
        Err(error) => std::task::Poll::Ready(Err(error)),
    })
    .await?
    .ok_or("actor completion")???;
    assert_eq!(f.registry.room_count(&session)?, 0);
    assert!(matches!(
        old.room.owner.lock().map_err(|_| "owner")?.state,
        OwnerState::IntentionalClosed { .. }
    ));
    assert!(
        !f.registry
            .state
            .lock()
            .map_err(|_| "registry")?
            .codes
            .contains_key(&code)
    );
    assert_eq!(tokio::time::Instant::now(), start + Duration::from_secs(31));
    reused_code_survives(f, old_identity, code).await
}

async fn reused_code_survives(
    f: &mut Fixture,
    old_identity: crate::ws::RoomIdentity,
    code: String,
) -> Result {
    f.room = f.create().await?;
    let session = f.auth.authenticate(f.token.clone()).await?;
    let replacement = f.registry.member(&session, f.room)?;
    {
        let mut state = f.registry.state.lock().map_err(|_| "registry")?;
        state.codes.insert(code.clone(), f.room.room_id);
    }
    let reused = f
        .registry
        .join(
            crate::ws::admission::AdmissionContext {
                token: f.token.clone(),
                address: "127.0.0.1".parse()?,
            },
            crate::ws::admission::JoinRoom {
                target: crate::ws::admission::JoinTarget::Code(code.clone()),
                password: None,
                buy_in: None,
            },
        )
        .await?;
    assert_eq!(reused.handle.identity(), replacement.identity());
    assert!(!reused.granted);
    assert_ne!(f.room, old_identity);
    subscribe(f, 22, 0).await?;
    std::mem::swap(&mut f.socket, &mut f.extra);
    subscribe(f, 23, 0).await?;
    f.probe.release();
    tokio::time::timeout(BOUND, f.probe.finished()).await?;
    for id in [24, 25] {
        f.command("request_snapshot", id).await?;
        assert!(
            matches!(receive(f).await?, ServerMessage::RoomSnapshot { snapshot, .. }
            if snapshot.room_id.0 == f.room.room_id && snapshot.revision.0.value() == 0)
        );
        accepted(receive(f).await?, id, 0);
        std::mem::swap(&mut f.socket, &mut f.extra);
    }
    assert_eq!(
        f.registry
            .state
            .lock()
            .map_err(|_| "registry")?
            .codes
            .get(&code),
        Some(&f.room.room_id)
    );
    Ok(())
}

#[tokio::test]
async fn real_admission_before_empty_deadline_receives_admin_before_snapshot() -> Result {
    let _custom = super::super::CUSTOM.lock().await;
    exercise(Fault::None, |f| Box::pin(async move {
        let token = super::guest(&f.auth).await?;
        f.command("update_settings", 20).await?;
        f.entered().await?;
        f.command("leave_room", 21).await?;
        assert!(matches!(receive(f).await?, ServerMessage::CommandResult { command_id, status: CommandStatus::Rejected { .. }, .. }
            if *command_id.0.as_uuid() == uuid::Uuid::from_u128(20)));
        accepted(receive(f).await?, 21, 1);
        tokio::time::advance(Duration::from_secs(29)).await;
        http::join(f, &token).await?;
        let session = f.auth.authenticate(token.clone()).await?;
        let member = f.registry.member(&session, f.room)?;
        assert!(member.seat()?.admin);
        f.extra = Some(f.connect_as(&token).await?);
        std::mem::swap(&mut f.socket, &mut f.extra);
        f.command("subscribe_room", 30).await?;
        assert!(matches!(receive(f).await?, ServerMessage::RoomSnapshot { snapshot, .. }
            if snapshot.admin_id.0 == session.principal().player_id() && snapshot.seats.len() == 1));
        accepted(receive(f).await?, 30, 2);
        tokio::time::advance(Duration::from_secs(2)).await;
        f.command("pause", 31).await?;
        assert!(matches!(receive(f).await?, ServerMessage::RoomUpdated { .. }));
        accepted(receive(f).await?, 31, 3);
        f.probe.release();
        tokio::time::timeout(BOUND, f.probe.finished()).await?;
        Ok(())
    })).await
}

async fn receive(f: &mut Fixture) -> Result<ServerMessage> {
    f.receive().await
}

fn exercise(
    fault: Fault,
    scenario: impl for<'a> FnOnce(&'a mut Fixture) -> futures_util::future::LocalBoxFuture<'a, Result>
    + 'static,
) -> futures_util::future::LocalBoxFuture<'static, Result> {
    Box::pin(async move {
        let mut f = Fixture::new(Probe::new(Stage::Solver, fault)).await?;
        let (release, held) = tokio::sync::oneshot::channel::<()>();
        let (started, ready) = tokio::sync::oneshot::channel();
        // A Tokio blocking task inhibits paused-clock auto-advance during real socket IO.
        let blocker = tokio::task::spawn_blocking(move || {
            started
                .send(())
                .map_err(|()| "blocking task start receiver dropped")?;
            held.blocking_recv()
                .expect_err("release sender is dropped during cleanup");
            Ok::<(), &'static str>(())
        });
        ready.await?;
        tokio::time::pause();
        let result = AssertUnwindSafe(scenario(&mut f)).catch_unwind().await;
        tokio::time::resume();
        drop(release);
        blocker.await??;
        let cleanup = f.finish().await;
        drop(f);
        match result {
            Ok(result) => {
                cleanup?;
                result
            }
            Err(panic) => {
                drop(cleanup);
                std::panic::resume_unwind(panic)
            }
        }
    })
}
