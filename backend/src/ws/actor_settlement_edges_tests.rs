use super::{
    Fixture, TestResult, departure_tests::admission, settlement_retry_tests::assert_failed,
};
use crate::{
    auth::{AuthError, Clock, Timestamp},
    engine::{money::Revision, traits::GameEngine},
    protocol::dto::views::Phase,
    ws::{
        admin::AdminCommand,
        commands::{ActorError, Message},
        settlement_port::SettlementRequest,
    },
};
use std::{
    future::Future,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    task::{Context, Waker},
};
use tokio::sync::{mpsc::error::TryRecvError, oneshot};

#[tokio::test]
async fn full_retry_queue_keeps_failure_and_close_eligible_until_drained() -> TestResult {
    Fixture::new()
        .await?
        .verify(|fixture| {
            Box::pin(async move {
                let frozen = fixture.fail_pending().await?;
                let session = fixture.member.session.clone();
                let accepted = fixture.actor.request_close(&session, None)?;
                let (reply, receiver) = oneshot::channel();
                let pending = fixture.actor.engine.pending_outcome().ok_or("pending")?;
                let outcome = pending.clone();
                fixture.actor.settlements.try_send(SettlementRequest {
                    outcome,
                    frozen_hand: None,
                    reply,
                })?;
                let result = fixture.admin_command(&session, AdminCommand::Resume);
                assert!(matches!(result, Err(ActorError::Busy)));
                assert_failed(fixture, accepted);
                frozen.assert_retained(fixture)?;
                let intent = fixture.actor.close_intent.as_ref().ok_or("intent")?;
                assert_eq!(intent.accepted, accepted);
                assert!(!fixture.actor.finalize_close()?);
                let filler = fixture.settlements.try_recv()?;
                drop((filler, receiver));
                assert_eq!(
                    fixture.admin_command(&session, AdminCommand::Resume)?,
                    accepted.checked_next()?
                );
                let request = fixture.settlements.try_recv()?;
                frozen.assert_request(&request);
                frozen.assert_retained(fixture)?;
                assert!(fixture.settlements.is_empty());
                let identity = request.outcome().identity();
                assert!(request.acknowledge(identity));
                fixture.drive_settlement().await?;
                assert!(fixture.actor.finalize_close()?);
                Ok(())
            })
        })
        .await
}

#[tokio::test]
async fn closed_retry_receiver_is_a_command_error_with_serviceable_failed_reads() -> TestResult {
    Fixture::new()
        .await?
        .verify(|fixture| {
            Box::pin(async move {
                let frozen = fixture.fail_pending().await?;
                let session = fixture.member.session.clone();
                let revision = fixture.actor.request_close(&session, None)?;
                fixture.settlements.close();
                for _ in 0..2 {
                    let result = fixture.admin_command(&session, AdminCommand::Resume);
                    assert!(matches!(result, Err(ActorError::Invariant)));
                    assert_failed(fixture, revision);
                    frozen.assert_retained(fixture)?;
                    let (reply, receiver) = oneshot::channel();
                    fixture
                        .actor
                        .dispatch(Message::Snapshot(session.clone(), reply))?;
                    assert_eq!(receiver.await??.phase, Phase::PersistenceFailed {});
                    let intent = fixture.actor.close_intent.as_ref().ok_or("intent")?;
                    assert_eq!(intent.accepted, revision);
                    assert!(!fixture.actor.finalize_close()?);
                    assert!(matches!(
                        fixture.settlements.try_recv(),
                        Err(TryRecvError::Disconnected)
                    ));
                }
                Ok(())
            })
        })
        .await
}

#[tokio::test]
async fn exhausted_retry_revision_rejects_before_enqueue_or_mutation() -> TestResult {
    Fixture::new()
        .await?
        .verify(|fixture| {
            Box::pin(async move {
                let frozen = fixture.fail_pending().await?;
                let session = fixture.member.session.clone();
                let accepted = fixture.actor.request_close(&session, None)?;
                fixture.actor.revision = Revision::new(u64::MAX);
                let result = fixture.admin_command(&session, AdminCommand::Resume);
                assert!(matches!(result, Err(ActorError::Invariant)));
                assert_failed(fixture, Revision::new(u64::MAX));
                frozen.assert_retained(fixture)?;
                let intent = fixture.actor.close_intent.as_ref().ok_or("intent")?;
                assert_eq!(intent.accepted, accepted);
                assert!(fixture.settlements.is_empty());
                Ok(())
            })
        })
        .await
}

#[tokio::test]
async fn cancelled_public_resume_reply_retains_exactly_one_accepted_retry() -> TestResult {
    let (fixture, _, handle) = Fixture::with_service().await?;
    fixture
        .verify(move |fixture| {
            Box::pin(async move {
                let frozen = fixture.fail_pending().await?;
                let revision = fixture.actor.revision;
                let mut resume = Box::pin(handle.resume(&fixture.member));
                assert!(
                    resume
                        .as_mut()
                        .poll(&mut Context::from_waker(Waker::noop()))
                        .is_pending()
                );
                drop(resume);
                let queued = fixture.actor.inbox.try_recv()?;
                assert!(matches!(
                    &queued,
                    Message::Admin {
                        command: AdminCommand::Resume,
                        ..
                    }
                ));
                fixture.actor.dispatch(queued)?;
                assert_eq!(fixture.actor.revision, revision.checked_next()?);
                assert_eq!(fixture.actor.public_phase(), Phase::Settling {});
                frozen.assert_retained(fixture)?;
                let session = fixture.member.session.clone();
                let result = fixture.admin_command(&session, AdminCommand::Resume);
                assert!(matches!(result, Err(ActorError::Settling)));
                assert_eq!(fixture.actor.revision, revision.checked_next()?);
                let request = fixture.settlements.try_recv()?;
                frozen.assert_request(&request);
                assert!(fixture.settlements.is_empty());
                assert!(fixture.actor.inbox.is_empty());
                let identity = request.outcome().identity();
                assert!(request.acknowledge(identity));
                fixture.drive_settlement().await?;
                assert!(fixture.actor.snapshot(&session)?.view.committed);
                Ok(())
            })
        })
        .await
}

#[tokio::test]
async fn nonadmin_and_foreign_session_cannot_consume_failed_retry_eligibility() -> TestResult {
    Fixture::new()
        .await?
        .verify(move |foreign_room| {
            let foreign_member = foreign_room.member.clone();
            Box::pin(async move {
                let (fixture, service, handle) = Fixture::with_service().await?;
                fixture
                    .verify(move |fixture| {
                        Box::pin(async move {
                            let frozen = fixture.fail_pending().await?;
                            let member = admission(fixture, &service).await?;
                            fixture.actor.admit_member(&member)?;
                            let foreign = admission(fixture, &service).await?;
                            let revision = fixture.actor.revision;
                            assert!(matches!(
                                handle.resume(&foreign_member).await,
                                Err(ActorError::Forbidden)
                            ));
                            assert!(fixture.actor.inbox.is_empty());
                            assert_failed(fixture, revision);
                            frozen.assert_retained(fixture)?;
                            assert!(fixture.settlements.is_empty());
                            for session in [&member.session, &foreign.session] {
                                let result = fixture.admin_command(session, AdminCommand::Resume);
                                assert!(matches!(result, Err(ActorError::Forbidden)));
                                assert_failed(fixture, revision);
                                frozen.assert_retained(fixture)?;
                                assert!(fixture.settlements.is_empty());
                            }
                            let session = fixture.member.session.clone();
                            fixture.admin_command(&session, AdminCommand::Resume)?;
                            frozen.assert_request(&fixture.settlements.try_recv()?);
                            Ok(())
                        })
                    })
                    .await
            })
        })
        .await
}

#[derive(Debug)]
struct ControllableClock(AtomicU64);

impl Clock for ControllableClock {
    fn now(&self) -> Result<Timestamp, AuthError> {
        Timestamp::new(self.0.load(Ordering::SeqCst))
    }
}

#[tokio::test]
async fn expired_admin_is_denied_before_failed_retry_and_live_admin_can_retry() -> TestResult {
    let clock = Arc::new(ControllableClock(AtomicU64::new(10)));
    let (fixture, service, _) = Fixture::with_clock(clock.clone()).await?;
    fixture
        .verify(move |fixture| {
            Box::pin(async move {
                clock.0.store(11, Ordering::SeqCst);
                let healthy = admission(fixture, &service).await?;
                let frozen = fixture.fail_pending().await?;
                fixture.actor.admit_member(&healthy)?;
                let player = healthy.session.principal().player_id();
                let before = fixture.actor.snapshot(&healthy.session)?;
                clock.0.store(86_410, Ordering::SeqCst);
                let expired = fixture.member.session.clone();
                let result = fixture.admin_command(&expired, AdminCommand::Resume);
                assert!(matches!(result, Err(ActorError::Forbidden)));
                assert_failed(fixture, before.revision);
                frozen.assert_retained(fixture)?;
                let after = fixture.actor.snapshot(&healthy.session)?;
                assert_eq!(after.view, before.view);
                assert_eq!(after.turn, before.turn);
                assert!(after.settling);
                assert!(fixture.settlements.is_empty());
                for (id, member) in &mut fixture.actor.members {
                    member.admin = *id == player;
                }
                fixture.actor.publish()?;
                fixture.admin_command(&healthy.session, AdminCommand::Resume)?;
                frozen.assert_request(&fixture.settlements.try_recv()?);
                Ok(())
            })
        })
        .await
}
