use super::{
    actor::RoomActor,
    commands::ActorError,
    game::RoomGame,
    settlement_port::{SettlementReceipt, SettlementRequest},
};
use crate::{
    engine::outcome::{GameOutcome, OutcomeIdentity},
    protocol::events::ChangeKind,
};
use tokio::sync::{mpsc::error::TrySendError, oneshot};

pub(super) enum SettlementTracker {
    Idle,
    InFlight {
        identity: OutcomeIdentity,
        receiver: oneshot::Receiver<SettlementReceipt>,
    },
    Unconfirmed(OutcomeIdentity),
    Failed(OutcomeIdentity),
}

pub(super) struct Completion {
    expected: OutcomeIdentity,
    receipt: Result<SettlementReceipt, oneshot::error::RecvError>,
}

impl SettlementTracker {
    pub(super) const fn failed(&self) -> Option<OutcomeIdentity> {
        match self {
            Self::Failed(identity) => Some(*identity),
            Self::Idle | Self::InFlight { .. } | Self::Unconfirmed(_) => None,
        }
    }

    pub(super) const fn identity(&self) -> Option<OutcomeIdentity> {
        match self {
            Self::Idle => None,
            Self::InFlight { identity, .. }
            | Self::Unconfirmed(identity)
            | Self::Failed(identity) => Some(*identity),
        }
    }

    pub(super) async fn wait(&mut self) -> Completion {
        match self {
            Self::InFlight { identity, receiver } => Completion {
                expected: *identity,
                receipt: receiver.await,
            },
            Self::Idle | Self::Unconfirmed(_) | Self::Failed(_) => std::future::pending().await,
        }
    }
}

impl<Engine: RoomGame> RoomActor<Engine> {
    pub(super) fn retry_settlement(
        &mut self,
    ) -> Result<crate::engine::money::Revision, ActorError> {
        let identity = self.settlement.failed().ok_or(ActorError::Settling)?;
        let outcome = self
            .engine
            .pending_outcome()
            .ok_or(ActorError::Invariant)?
            .settlement();
        if outcome.identity() != identity {
            return Err(ActorError::Invariant);
        }
        let revision = self
            .revision
            .checked_next()
            .map_err(|_| ActorError::Invariant)?;
        let (reply, receiver) = oneshot::channel();
        self.settlements
            .try_send(SettlementRequest {
                outcome: outcome.clone(),
                reply,
            })
            .map_err(|error| match error {
                TrySendError::Full(_) => ActorError::Busy,
                TrySendError::Closed(_) => ActorError::Invariant,
            })?;
        self.settlement = SettlementTracker::InFlight { identity, receiver };
        self.revision = revision;
        self.room.notify_lobby();
        self.publish_transport(ChangeKind::StateChanged);
        Ok(revision)
    }

    pub(super) fn submit_settlement(&mut self) -> Result<(), ActorError> {
        let Some(outcome) = self.engine.pending_outcome() else {
            return Ok(());
        };
        let outcome = outcome.settlement();
        let identity = outcome.identity();
        if self.settlement.identity() == Some(identity) {
            return Ok(());
        }
        let (reply, receiver) = oneshot::channel();
        self.settlement = match self.settlements.try_send(SettlementRequest {
            outcome: outcome.clone(),
            reply,
        }) {
            Ok(()) => SettlementTracker::InFlight { identity, receiver },
            Err(TrySendError::Closed(_)) => SettlementTracker::Unconfirmed(identity),
            Err(TrySendError::Full(_)) => return Err(ActorError::Invariant),
        };
        Ok(())
    }

    pub(super) fn complete_settlement(&mut self, completion: Completion) -> Result<(), ActorError> {
        let Completion {
            expected: reported,
            receipt,
        } = completion;
        let SettlementTracker::InFlight { identity, .. } = &self.settlement else {
            return Ok(());
        };
        let expected = *identity;
        if expected != reported {
            return Ok(());
        }
        self.settlement = SettlementTracker::Unconfirmed(expected);
        if self
            .engine
            .pending_outcome()
            .map(|outcome| outcome.settlement().identity())
            != Some(expected)
        {
            return Ok(());
        }
        match receipt {
            Ok(SettlementReceipt::Succeeded(received)) if received == expected => {
                let transition = self.prepare_transition()?;
                self.engine.commit_outcome(received)?;
                self.settlement = SettlementTracker::Idle;
                self.committed_control();
                self.finish_transition(transition, ChangeKind::HandCompleted)?;
            }
            Ok(SettlementReceipt::Failed) => {
                let revision = self
                    .revision
                    .checked_next()
                    .map_err(|_| ActorError::Invariant)?;
                self.settlement = SettlementTracker::Failed(expected);
                self.revision = revision;
                self.room.notify_lobby();
                self.publish_transport(ChangeKind::StateChanged);
            }
            Ok(SettlementReceipt::Succeeded(_)) | Err(_) => {}
        }
        Ok(())
    }
}
