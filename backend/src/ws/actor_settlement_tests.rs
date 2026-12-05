use super::{Fixture, TestResult, fake};
use crate::{
    protocol::dto::views::Phase,
    ws::commands::{ActionContext, ActorError, Message},
};
use futures_util::FutureExt;
use tokio::sync::oneshot;

#[path = "actor_durable_retry_tests.rs"]
mod durable_retry_tests;

impl Fixture {
    pub(super) async fn verify(
        mut self,
        scenario: impl for<'a> FnOnce(&'a mut Self) -> futures_util::future::BoxFuture<'a, TestResult>
        + Send,
    ) -> TestResult {
        let result = match std::panic::AssertUnwindSafe(tokio::time::timeout(
            std::time::Duration::from_secs(5),
            scenario(&mut self),
        ))
        .catch_unwind()
        .await
        {
            Ok(Ok(result)) => Ok(result.map_err(|error| error.to_string())),
            Ok(Err(error)) => Ok(Err(error.to_string())),
            Err(panic) => Err(panic),
        };
        let cleanup = self.close().await;
        match result {
            Ok(result) => {
                cleanup?;
                result.map_err(Into::into)
            }
            Err(panic) => {
                cleanup?;
                std::panic::resume_unwind(panic)
            }
        }
    }

    pub(super) async fn drive_settlement(&mut self) -> Result<(), ActorError> {
        match self.actor.settlement {
            crate::ws::actor_settlement::SettlementTracker::InFlight { .. } => {
                let completion = self.actor.settlement.wait().await;
                self.actor.complete_settlement(completion)
            }
            crate::ws::actor_settlement::SettlementTracker::Idle
            | crate::ws::actor_settlement::SettlementTracker::Unconfirmed(_)
            | crate::ws::actor_settlement::SettlementTracker::Failed(_) => Ok(()),
        }
    }

    pub(super) fn finish(&mut self) -> Result<(), ActorError> {
        let turn = self.actor.turn.ok_or(ActorError::Stale)?;
        let (reply, mut receiver) = oneshot::channel();
        self.actor.dispatch(Message::Action {
            session: self.member.session.clone(),
            context: ActionContext {
                room: self.member.identity(),
                revision: self.actor.revision,
                hand: turn.hand,
                turn: turn.id,
            },
            action: fake::Action::Finish {},
            reply,
        })?;
        receiver.try_recv().map_err(|_| ActorError::Invariant)??;
        Ok(())
    }
}

#[tokio::test]
async fn explicit_failure_is_visible_without_awards() -> TestResult {
    Fixture::new()
        .await?
        .verify(|fixture| {
            Box::pin(async move {
                fixture.start()?;
                fixture.finish()?;
                let request = fixture.settlements.try_recv()?;
                let pending = fixture.actor.snapshot(&fixture.member.session)?;
                let generation = fixture.actor.generation;

                assert!(request.fail());
                fixture.drive_settlement().await?;

                assert_eq!(fixture.actor.public_phase(), Phase::PersistenceFailed {});
                let failed = fixture.actor.snapshot(&fixture.member.session)?;
                assert_eq!(failed.view, pending.view);
                assert!(failed.settling && failed.turn.is_none());
                assert_eq!(failed.revision, pending.revision.checked_next()?);
                assert_eq!(fixture.actor.generation, generation);
                Ok(())
            })
        })
        .await
}
