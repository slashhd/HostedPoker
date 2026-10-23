use super::{
    http::{Http, Result},
    rooms, wire,
};
use futures_util::FutureExt;
use openholdem_backend::{
    protocol::{errors::ProtocolError, events::ServerMessage},
    ws::{
        actor::RoomActor,
        clock::TokioClock,
        nlhe::{NlheAdapter, NlheGame},
    },
};
use std::sync::Arc;

#[tokio::test]
async fn initialized_observer_recovers_after_temporary_capture_failure_without_resubscribing()
-> Result<()> {
    recover_initialized(false).await
}

#[tokio::test]
async fn rejected_resubscription_preserves_the_previously_initialized_observer() -> Result<()> {
    recover_initialized(true).await
}

async fn recover_initialized(resubscribe: bool) -> Result<()> {
    let mut http = Http::new().await?;
    let owner = http.fixture.guest().await?;
    let reader = http.fixture.guest().await?;
    let trigger = http.fixture.guest().await?;
    let recovery = http.fixture.guest().await?;
    let request = rooms::creation("Recovering actor", 6)?;
    let room = http
        .fixture
        .registry
        .create(http.fixture.context(&owner), request)
        .await?;
    let mut socket = wire::connect(&http, &reader).await?;
    wire::hello(&mut socket, &reader).await?;
    wire::subscribe(&mut socket, 1).await?;
    let initial = wire::snapshot(&mut socket, true).await?;
    wire::ack(&mut socket, 1, initial.revision).await?;
    assert_eq!(initial.rooms.len(), 1);
    let (actor, handle, _settlements) = RoomActor::attach(
        &room.handle,
        |settings, grants| NlheGame::new(settings, grants, None),
        Arc::new(TokioClock),
    )?;
    let mut reads = Vec::new();
    for _ in 0..256 {
        let mut read = Box::pin(handle.snapshot::<NlheAdapter>(&room.handle));
        assert!(read.as_mut().now_or_never().is_none());
        reads.push(read);
    }
    let request = rooms::creation("During outage", 6)?;
    http.fixture
        .registry
        .create(http.fixture.context(&trigger), request)
        .await?;
    assert!(matches!(
        wire::receive(&mut socket).await?,
        ServerMessage::Error {
            error: ProtocolError::RoomUnavailable {},
            ..
        }
    ));
    if resubscribe {
        wire::subscribe(&mut socket, 2).await?;
        rejected(&mut socket, 2).await?;
    }
    let mut tasks = tokio::task::JoinSet::new();
    tasks.spawn(actor.run());
    for read in reads {
        read.await?;
    }
    let request = rooms::creation("After recovery", 6)?;
    http.fixture
        .registry
        .create(http.fixture.context(&recovery), request)
        .await?;
    let fresh = wire::snapshot(&mut socket, false).await?;
    assert_eq!(fresh.rooms.len(), 3);
    assert!(fresh.revision.0 > initial.revision.0);
    assert_eq!(
        fresh
            .rooms
            .iter()
            .find(|summary| summary.room_id.0 == room.handle.identity().room_id)
            .ok_or("recovered room")?
            .occupied_seats,
        1.try_into()?
    );
    socket.close(None).await?;
    tasks.abort_all();
    while let Some(result) = tasks.join_next().await {
        assert!(result.is_err_and(|error| error.is_cancelled()));
    }
    http.close().await
}

#[tokio::test]
async fn failed_initial_subscription_is_rejected_and_requires_a_fresh_successful_subscribe()
-> Result<()> {
    let mut http = Http::new().await?;
    let owner = http.fixture.guest().await?;
    let reader = http.fixture.guest().await?;
    let trigger = http.fixture.guest().await?;
    let room = http
        .fixture
        .registry
        .create(
            http.fixture.context(&owner),
            rooms::creation("Initially busy", 6)?,
        )
        .await?;
    let (actor, handle, _settlements) = RoomActor::attach(
        &room.handle,
        |settings, grants| NlheGame::new(settings, grants, None),
        Arc::new(TokioClock),
    )?;
    let mut reads = Vec::new();
    for _ in 0..256 {
        let mut read = Box::pin(handle.snapshot::<NlheAdapter>(&room.handle));
        assert!(read.as_mut().now_or_never().is_none());
        reads.push(read);
    }
    let mut socket = wire::connect(&http, &reader).await?;
    wire::hello(&mut socket, &reader).await?;
    wire::subscribe(&mut socket, 1).await?;
    rejected(&mut socket, 1).await?;
    let mut tasks = tokio::task::JoinSet::new();
    tasks.spawn(actor.run());
    for read in reads {
        read.await?;
    }
    http.fixture
        .registry
        .create(
            http.fixture.context(&trigger),
            rooms::creation("Recovered", 6)?,
        )
        .await?;
    wire::subscribe(&mut socket, 2).await?;
    let fresh = wire::snapshot(&mut socket, true).await?;
    assert_eq!(fresh.rooms.len(), 2);
    wire::ack(&mut socket, 2, fresh.revision).await?;
    socket.close(None).await?;
    tasks.abort_all();
    while let Some(result) = tasks.join_next().await {
        assert!(result.is_err_and(|error| error.is_cancelled()));
    }
    http.close().await
}

async fn rejected(socket: &mut wire::Socket, id: u32) -> Result<()> {
    match wire::receive(socket).await? {
        ServerMessage::CommandResult {
            command_id,
            status:
                openholdem_backend::protocol::events::CommandStatus::Rejected {
                    error: ProtocolError::RoomUnavailable {},
                },
            ..
        } => {
            assert_eq!(command_id.0.to_string(), wire::command(id));
            Ok(())
        }
        other => Err(format!("expected rejected subscription, got {other:?}").into()),
    }
}
