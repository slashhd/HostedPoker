use super::{
    actor::RoomActor,
    commands::ActorError,
    game::RoomGame,
    settlement_port::{SettlementReceipt, SettlementRequest},
};
use crate::{
    db::hands::{CompletedAt, CompletionMetadata, FrozenHand, IncarnationId},
    engine::outcome::{GameOutcome, OutcomeIdentity},
    protocol::events::ChangeKind,
};
use std::sync::Arc;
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
    /// Installs the shared durable port immediately after attach, before spawning.
    pub(crate) fn enable_durable_settlements(
        &mut self,
        sender: tokio::sync::mpsc::Sender<SettlementRequest>,
        clock: Arc<dyn crate::auth::Clock>,
    ) {
        self.settlements = sender;
        self.settlement_clock = Some(clock);
    }

    fn freeze_settlement(&mut self) -> Result<(), ActorError> {
        self.retain_settlement()?;
        if self.frozen_hand.is_some() {
            return Ok(());
        }
        let Some(clock) = &self.settlement_clock else {
            return Ok(());
        };
        let completed_at = CompletedAt::new(clock.now().map_err(|_| ActorError::Busy)?.seconds())
            .map_err(|_| ActorError::Busy)?;
        let metadata = CompletionMetadata {
            room_id: self.room.identity.room_id,
            incarnation_id: IncarnationId(self.room.identity.incarnation_id),
            completed_at,
        };
        let outcome = self.engine.pending_outcome().ok_or(ActorError::Invariant)?;
        self.frozen_hand = Some(Arc::new(
            FrozenHand::new(metadata, outcome.settlement()).map_err(|_| ActorError::Busy)?,
        ));
        self.retain_settlement()
    }

    fn retain_settlement(&self) -> Result<(), ActorError> {
        if let Some(ledger) = &self.completion_ledger {
            let outcome = self.engine.pending_outcome().ok_or(ActorError::Invariant)?;
            ledger.lock().map_err(|_| ActorError::Invariant)?.record(
                super::runtime::durable::PendingCompletion {
                    identity: super::runtime::UnfrozenCompletion {
                        room: self.room.identity,
                        outcome: outcome.settlement().identity(),
                    },
                    frozen_hand: self.frozen_hand.clone(),
                },
            )?;
        }
        Ok(())
    }

    pub(super) fn retry_settlement(
        &mut self,
    ) -> Result<crate::engine::money::Revision, ActorError> {
        let identity = self.settlement.failed().ok_or(ActorError::Settling)?;
        self.freeze_settlement()?;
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
                frozen_hand: self.frozen_hand.clone(),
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
        if self.engine.settlement_planning() {
            return self.retain_planning();
        }
        let Some(outcome) = self.engine.pending_outcome() else {
            return Ok(());
        };
        let outcome = outcome.settlement();
        let identity = outcome.identity();
        if self.settlement.identity() == Some(identity) {
            return Ok(());
        }
        if self.freeze_settlement().is_err() {
            self.settlement = SettlementTracker::Failed(identity);
            self.room.notify_lobby();
            self.publish_transport(ChangeKind::StateChanged);
            return Ok(());
        }
        let outcome = self
            .engine
            .pending_outcome()
            .ok_or(ActorError::Invariant)?
            .settlement();
        let (reply, receiver) = oneshot::channel();
        self.settlement = match self.settlements.try_send(SettlementRequest {
            outcome: outcome.clone(),
            frozen_hand: self.frozen_hand.clone(),
            reply,
        }) {
            Ok(()) => SettlementTracker::InFlight { identity, receiver },
            Err(TrySendError::Closed(_)) if self.settlement_clock.is_none() => {
                SettlementTracker::Unconfirmed(identity)
            }
            Err(TrySendError::Full(_) | TrySendError::Closed(_)) => {
                SettlementTracker::Failed(identity)
            }
        };
        if self.settlement.failed().is_some() {
            self.room.notify_lobby();
            self.publish_transport(ChangeKind::StateChanged);
        }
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
                let result_hold = self.prepare_result_hold()?;
                self.engine.commit_outcome(received)?;
                self.frozen_hand = None;
                let released = self.release_retired_members()?;
                self.settlement = SettlementTracker::Idle;
                self.committed_control();
                self.result_hold = result_hold;
                self.finish_transition(transition, ChangeKind::HandCompleted)?;
                drop(released);
                if self.members.is_empty() {
                    self.arm_empty()?;
                }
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
