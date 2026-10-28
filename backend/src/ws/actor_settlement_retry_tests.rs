use super::{Fixture, TestResult, fake};
use crate::{
    auth::SessionLease,
    engine::{money::Revision, outcome::PendingOutcome, traits::GameEngine},
    protocol::{dto::views::Phase, events::ServerMessage},
    ws::{
        admin::{AdminCommand, Control},
        commands::{ActorError, Message},
        delivery::Delivery,
        game::RoomGame,
        settlement_port::SettlementRequest,
    },
};
use std::sync::Arc;
use tokio::sync::{mpsc::error::TryRecvError, oneshot};

pub(super) struct Frozen {
    outcome: PendingOutcome,
    view: fake::View,
    generation: u64,
    hand: Option<crate::engine::ids::HandId>,
    seat: crate::ws::SeatView,
}

pub(super) fn assert_failed(fixture: &Fixture, revision: Revision) {
    assert_eq!(fixture.actor.revision, revision);
    assert_eq!(fixture.actor.public_phase(), Phase::PersistenceFailed {});
    assert!(fixture.actor.settlement.failed().is_some());
}

impl Frozen {
    pub(super) fn capture(
        fixture: &Fixture,
        request: &SettlementRequest,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            outcome: request.outcome().clone(),
            view: fixture.actor.snapshot(&fixture.member.session)?.view,
            generation: fixture.actor.generation,
            hand: fixture.actor.hand,
            seat: fixture.member.seat()?,
        })
    }

    pub(super) fn assert_retained(&self, fixture: &Fixture) -> TestResult {
        assert_eq!(fixture.actor.engine.pending_outcome(), Some(&self.outcome));
        let view = fixture.actor.engine.project_for(self.view.recipient)?;
        assert_eq!(view, self.view);
        assert!(fixture.actor.turn.is_none());
        assert_eq!(fixture.actor.generation, self.generation);
        assert_eq!(fixture.actor.hand, self.hand);
        let seat = fixture.actor.engine.balance(self.seat.player_id)?;
        assert_eq!(
            (seat.stack, seat.inventory),
            (self.seat.stack, self.seat.inventory.clone())
        );
        Ok(())
    }

    pub(super) fn assert_request(&self, request: &SettlementRequest) {
        let actual = request.outcome();
        let expected = &self.outcome;
        assert_eq!(actual, expected);
        assert_eq!(actual.canonical_payload(), expected.canonical_payload());
        assert_eq!(actual.identity(), expected.identity());
        assert_eq!(
            actual.identity().payload_hash(),
            expected.identity().payload_hash()
        );
        assert_eq!(actual.start(), expected.start());
        assert_eq!(actual.results(), expected.results());
    }
}

impl Fixture {
    pub(super) fn admin_command(
        &mut self,
        session: &SessionLease,
        command: AdminCommand,
    ) -> Result<Revision, ActorError> {
        let (reply, mut receiver) = oneshot::channel();
        self.actor.dispatch(Message::Admin {
            session: session.clone(),
            command,
            reply,
        })?;
        receiver.try_recv().map_err(|_| ActorError::Invariant)?
    }

    pub(super) async fn fail_pending(&mut self) -> Result<Frozen, Box<dyn std::error::Error>> {
        self.start()?;
        self.finish()?;
        let request = self.settlements.try_recv()?;
        let frozen = Frozen::capture(self, &request)?;
        assert!(request.fail());
        self.drive_settlement().await?;
        frozen.assert_retained(self)?;
        Ok(frozen)
    }
}

#[tokio::test]
async fn repeated_failure_retries_the_independently_saved_first_request() -> TestResult {
    Fixture::new()
        .await?
        .verify(|fixture| {
            Box::pin(async move {
                let frozen = fixture.fail_pending().await?;
                let session = fixture.member.session.clone();
                for _ in 0..3 {
                    let failed = fixture.actor.revision;
                    let accepted = fixture.admin_command(&session, AdminCommand::Resume)?;
                    assert_eq!(accepted, failed.checked_next()?);
                    assert_eq!(fixture.actor.public_phase(), Phase::Settling {});
                    frozen.assert_retained(fixture)?;
                    assert!(matches!(
                        fixture.admin_command(&session, AdminCommand::Resume),
                        Err(ActorError::Settling)
                    ));
                    assert_eq!(fixture.actor.revision, accepted);
                    let request = fixture.settlements.try_recv()?;
                    frozen.assert_request(&request);
                    assert!(matches!(
                        fixture.settlements.try_recv(),
                        Err(TryRecvError::Empty)
                    ));
                    assert!(request.fail());
                    fixture.drive_settlement().await?;
                    assert_eq!(fixture.actor.revision, accepted.checked_next()?);
                    assert_eq!(fixture.actor.public_phase(), Phase::PersistenceFailed {});
                    frozen.assert_retained(fixture)?;
                }
                Ok(())
            })
        })
        .await
}

async fn pause_survives_retry(before_failure: bool) -> TestResult {
    let fixture = Fixture::new().await?;
    fixture
        .verify(move |fixture| {
            Box::pin(async move {
                fixture.start()?;
                let session = fixture.member.session.clone();
                if before_failure {
                    fixture.admin_command(&session, AdminCommand::Pause)?;
                }
                fixture.finish()?;
                let request = fixture.settlements.try_recv()?;
                let frozen = Frozen::capture(fixture, &request)?;
                assert!(request.fail());
                fixture.drive_settlement().await?;
                if !before_failure {
                    fixture.admin_command(&session, AdminCommand::Pause)?;
                }
                assert!(matches!(fixture.actor.control, Control::PauseRequested));
                fixture.admin_command(&session, AdminCommand::Resume)?;
                assert!(matches!(fixture.actor.control, Control::PauseRequested));
                frozen.assert_retained(fixture)?;
                let request = fixture.settlements.try_recv()?;
                frozen.assert_request(&request);
                let identity = request.outcome().identity();
                assert!(request.acknowledge(identity));
                fixture.drive_settlement().await?;
                assert!(matches!(fixture.actor.control, Control::Paused));
                assert_eq!(fixture.actor.public_phase(), Phase::Paused {});
                assert!(fixture.actor.snapshot(&session)?.view.committed);
                assert!(matches!(fixture.start(), Err(ActorError::Paused)));
                let committed = fixture.actor.revision;
                assert_eq!(
                    fixture.admin_command(&session, AdminCommand::Resume)?,
                    committed.checked_next()?
                );
                assert!(matches!(fixture.actor.control, Control::Running));
                assert_eq!(fixture.actor.public_phase(), Phase::ResultDisplay {});
                assert!(matches!(
                    fixture.settlements.try_recv(),
                    Err(TryRecvError::Empty)
                ));
                Ok(())
            })
        })
        .await
}

#[tokio::test]
async fn pause_before_failure_requires_a_second_postcommit_resume() -> TestResult {
    pause_survives_retry(true).await
}

#[tokio::test]
async fn pause_during_failure_requires_a_second_postcommit_resume() -> TestResult {
    pause_survives_retry(false).await
}

async fn close_survives_retry(before_failure: bool) -> TestResult {
    let fixture = Fixture::new().await?;
    fixture.verify(move |fixture| Box::pin(async move {
        fixture.start()?;
        let session = fixture.member.session.clone();
        let sink = Arc::new(Delivery::new(session.clone()));
        assert!(sink.bind(fixture.member.clone()));
        let requester = Arc::downgrade(&sink);
        if before_failure {
            fixture.actor.request_close(&session, Some(requester.clone()))?;
        }
        fixture.finish()?;
        let request = fixture.settlements.try_recv()?;
        let frozen = Frozen::capture(fixture, &request)?;
        assert!(request.fail());
        fixture.drive_settlement().await?;
        if !before_failure {
            fixture.actor.request_close(&session, Some(requester.clone()))?;
        }
        let accepted = fixture.actor.close_intent.as_ref().ok_or("intent")?.accepted;
        for _ in 0..2 {
            assert!(!fixture.actor.finalize_close()?);
            assert!(sink.pop().is_none());
            fixture.admin_command(&session, AdminCommand::Resume)?;
            let revision = fixture.actor.revision;
            assert!(matches!(fixture.admin_command(&session, AdminCommand::Resume), Err(ActorError::Closed)));
            assert_eq!(fixture.actor.revision, revision);
            frozen.assert_retained(fixture)?;
            let intent = fixture.actor.close_intent.as_ref().ok_or("intent")?;
            assert_eq!(intent.accepted, accepted);
            assert!(intent.requester.as_ref().ok_or("requester")?.ptr_eq(&requester));
            assert!(!fixture.actor.finalize_close()?);
            let request = fixture.settlements.try_recv()?;
            frozen.assert_request(&request);
            assert!(matches!(fixture.settlements.try_recv(), Err(TryRecvError::Empty)));
            assert!(request.fail());
            fixture.drive_settlement().await?;
        }
        fixture.admin_command(&session, AdminCommand::Resume)?;
        let request = fixture.settlements.try_recv()?;
        frozen.assert_request(&request);
        let identity = request.outcome().identity();
        let revision = fixture.actor.revision.checked_next()?;
        assert!(request.acknowledge(identity));
        fixture.drive_settlement().await?;
        assert!(fixture.actor.snapshot(&session)?.view.committed);
        assert_eq!(fixture.actor.revision, revision);
        assert!(sink.pop().is_none());
        fixture.drive_settlement().await?;
        assert_eq!(fixture.actor.revision, revision);
        assert!(fixture.actor.finalize_close()?);
        assert!(fixture.actor.members.is_empty());
        assert!(matches!(serde_json::from_str::<ServerMessage>(&sink.pop().ok_or("terminal")?)?, ServerMessage::RoomClosed { revision: closed, .. } if closed.0 == revision));
        assert!(sink.pop().is_none());
        Ok(())
    })).await
}

#[tokio::test]
async fn close_before_failure_survives_repeated_retry_until_exact_success() -> TestResult {
    close_survives_retry(true).await
}

#[tokio::test]
async fn close_after_failure_survives_repeated_retry_until_exact_success() -> TestResult {
    close_survives_retry(false).await
}
