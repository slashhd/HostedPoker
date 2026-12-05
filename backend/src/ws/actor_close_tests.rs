use super::{Fixture, TestResult, fake};
use crate::{
    engine::{
        money::Revision,
        outcome::{OutcomeIdentity, PayloadHash},
        traits::GameEngine,
    },
    ws::{
        commands::{ActionContext, ActorError, DepartureRequest, Message, SystemCommand},
        delivery::Delivery,
        ownership::OwnerState,
    },
};
use std::sync::Arc;
use tokio::sync::oneshot;

#[tokio::test]
async fn exhausted_close_revision_is_mutation_free() -> TestResult {
    let mut fixture = Fixture::new().await?;
    fixture.actor.revision = Revision::new(u64::MAX);
    let session = fixture.member.session.clone();
    let result = fixture.actor.request_close(&session, None);
    assert!(matches!(result, Err(ActorError::Invariant)));
    assert!(fixture.actor.close_intent.is_none());
    assert_eq!(fixture.actor.revision.value(), u64::MAX);
    assert!(fixture.member.seat().is_ok());
    fixture.close().await
}

#[tokio::test]
async fn pending_intent_rejects_controls_and_preserves_wrong_receipt_outcome() -> TestResult {
    let mut fixture = Fixture::new().await?;
    fixture.start()?;
    let session = fixture.member.session.clone();
    let accepted = fixture.actor.request_close(&session, None)?;
    assert!(!fixture.actor.finalize_close()?);
    let turn = fixture.actor.turn.ok_or("turn")?;
    let (reply, receiver) = oneshot::channel();
    fixture.actor.dispatch(Message::Action {
        session: session.clone(),
        context: ActionContext {
            room: fixture.member.identity(),
            revision: accepted,
            hand: turn.hand,
            turn: turn.id,
        },
        action: fake::Action::Finish {},
        reply,
    })?;
    receiver.await??;
    let pending = fixture
        .actor
        .engine
        .pending_outcome()
        .ok_or("outcome")?
        .clone();
    let revision = fixture.actor.revision;
    assert!(matches!(
        fixture.actor.request_close(&session, None),
        Err(ActorError::Closed)
    ));
    assert!(matches!(
        fixture.actor.start(&session),
        Err(ActorError::Closed)
    ));
    assert!(matches!(
        fixture.actor.check_settings(&session),
        Err(ActorError::Closed)
    ));
    for command in [
        crate::ws::admin::AdminCommand::Pause,
        crate::ws::admin::AdminCommand::Resume,
    ] {
        assert!(matches!(
            fixture.actor.administer(&session, command),
            Err(ActorError::Closed)
        ));
    }
    let (reply, receiver) = oneshot::channel();
    fixture.actor.dispatch(Message::Depart(DepartureRequest {
        session: session.clone(),
        seal: None,
        reply,
    }))?;
    assert!(matches!(receiver.await?, Err(ActorError::Closed)));
    let request = fixture.settlements.try_recv()?;
    assert!(request.acknowledge(OutcomeIdentity::new(
        pending.identity().hand_id(),
        PayloadHash::from_bytes([0; 32]),
    )));
    fixture.drive_settlement().await?;
    assert!(!fixture.actor.finalize_close()?);
    assert_eq!(fixture.actor.revision, revision);
    assert_eq!(fixture.actor.engine.pending_outcome(), Some(&pending));
    assert!(fixture.actor.snapshot(&session)?.settling);
    fixture.close().await
}

#[tokio::test]
async fn pending_intent_finalizes_only_after_its_exact_owned_receipt() -> TestResult {
    let mut fixture = Fixture::new().await?;
    fixture.start()?;
    fixture.actor.request_close(&fixture.member.session, None)?;
    assert!(!fixture.actor.finalize_close()?);
    fixture.finish()?;
    let request = fixture.settlements.try_recv()?;
    let identity = request.outcome().identity();
    let revision = fixture.actor.revision;
    assert!(!fixture.actor.finalize_close()?);
    assert!(request.acknowledge(identity));
    fixture.drive_settlement().await?;
    fixture.drive_settlement().await?;
    assert!(fixture.actor.engine.pending_outcome().is_none());
    assert!(
        fixture
            .actor
            .snapshot(&fixture.member.session)?
            .view
            .committed
    );
    assert!(fixture.actor.finalize_close()?);
    assert_eq!(fixture.actor.revision, revision.checked_next()?);
    assert!(fixture.actor.members.is_empty());
    fixture.close().await
}

#[tokio::test]
async fn commit_revision_overflow_is_fatal_without_terminal_or_awards() -> TestResult {
    let mut fixture = Fixture::new().await?;
    fixture.start()?;
    let session = fixture.member.session.clone();
    let sink = Arc::new(Delivery::new(session.clone()));
    assert!(sink.bind(fixture.member.clone()));
    fixture
        .actor
        .request_close(&session, Some(Arc::downgrade(&sink)))?;
    fixture.finish()?;
    let request = fixture.settlements.try_recv()?;
    let identity = request.outcome().identity();
    fixture.actor.revision = Revision::new(u64::MAX);
    assert!(request.acknowledge(identity));
    let result = fixture.drive_settlement().await;
    assert!(matches!(result, Err(ActorError::Invariant)));
    assert!(fixture.actor.engine.pending_outcome().is_some());
    let room = Arc::clone(&fixture.actor.room);
    fixture.close().await?;
    assert!(!sink.is_open());
    assert!(sink.pop().is_none());
    assert!(matches!(
        room.owner.lock().map_err(|_| "owner")?.state,
        OwnerState::Stopped
    ));
    Ok(())
}

#[tokio::test]
async fn failure_after_closing_mark_stops_requester_and_never_preserves_marker() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let sink = Arc::new(Delivery::new(fixture.member.session.clone()));
    assert!(sink.bind(fixture.member.clone()));
    fixture
        .actor
        .request_close(&fixture.member.session, Some(Arc::downgrade(&sink)))?;
    sink.mark_closing(fixture.member.identity());
    fixture.actor.room.owner.lock().map_err(|_| "owner")?.state = OwnerState::Stopped;
    assert!(matches!(
        fixture.actor.finalize_close(),
        Err(ActorError::Invariant)
    ));
    assert!(!fixture.actor.close_completed);
    fixture.close().await?;
    assert!(!sink.is_open());
    assert!(sink.pop().is_none());
    Ok(())
}

#[tokio::test]
async fn only_completed_close_survives_actor_drop() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let sink = Arc::new(Delivery::new(fixture.member.session.clone()));
    assert!(sink.bind(fixture.member.clone()));
    fixture.actor.subscribers.push(Arc::downgrade(&sink));
    fixture
        .actor
        .request_close(&fixture.member.session, Some(Arc::downgrade(&sink)))?;
    assert!(fixture.actor.finalize_close()?);
    let room = Arc::clone(&fixture.actor.room);
    let Fixture {
        actor,
        settlements: _,
        member: _,
        mut runtime,
        database,
        _disk,
    } = fixture;
    drop(actor);
    assert!(sink.is_open());
    let terminal = sink.pop().ok_or("terminal")?;
    assert!(
        matches!(serde_json::from_str::<crate::protocol::events::ServerMessage>(&terminal)?, crate::protocol::events::ServerMessage::RoomClosed { revision, .. } if revision.0.value() == 1)
    );
    assert!(sink.pop().is_none());
    assert!(matches!(
        room.owner.lock().map_err(|_| "owner")?.state,
        OwnerState::IntentionalClosed { .. }
    ));
    runtime.shutdown().await?;
    database.pool().close().await;
    Ok(())
}

#[tokio::test]
async fn close_intent_preserves_turn_deadline_and_timeout_progress() -> TestResult {
    let mut fixture = Fixture::new().await?;
    tokio::time::pause();
    fixture.start()?;
    let turn = fixture.actor.turn.ok_or("turn")?;
    let accepted = fixture.actor.request_close(&fixture.member.session, None)?;
    assert_eq!(fixture.actor.turn, Some(turn));
    tokio::time::advance(std::time::Duration::from_secs(30)).await;

    fixture.actor.system(SystemCommand::Timeout(turn))?;

    assert_eq!(fixture.actor.revision, accepted.checked_next()?);
    assert_eq!(fixture.actor.engine.project_for(turn.player)?.steps, 1);
    assert!(!fixture.actor.finalize_close()?);
    tokio::time::resume();
    fixture.close().await
}
