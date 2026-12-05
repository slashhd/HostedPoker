use super::{RoomRuntime, RoomService, RuntimeError, UnfrozenCompletion, ownership::State};
use crate::{
    auth::Clock,
    db::{hands::FrozenHand, persistence::PersistenceClient},
    ws::{RoomIdentity, registry::RoomRegistry, settlement_port::SettlementRequest},
};
use std::{
    sync::{Arc, Mutex},
    task::Poll,
};
use tokio::{sync::mpsc, task::JoinHandle};

pub(super) const CAPACITY: usize = 128;

#[derive(Debug)]
pub(in crate::ws) struct PendingCompletion {
    pub identity: UnfrozenCompletion,
    pub frozen_hand: Option<Arc<FrozenHand>>,
}

/// One completion per retained room, published before freezing or channel submission.
#[derive(Debug)]
pub(in crate::ws) struct Ledger {
    pub(super) receiver: mpsc::Receiver<SettlementRequest>,
    pub(super) pending: Vec<PendingCompletion>,
    pub(super) planning: Vec<super::PlanningHand>,
}

impl Ledger {
    pub(in crate::ws) fn new(receiver: mpsc::Receiver<SettlementRequest>) -> Self {
        Self {
            receiver,
            pending: Vec::with_capacity(CAPACITY),
            planning: Vec::with_capacity(CAPACITY),
        }
    }

    pub(in crate::ws) fn record_planning(
        &mut self,
        hand: super::PlanningHand,
    ) -> Result<(), crate::ws::commands::ActorError> {
        if self
            .pending
            .iter()
            .any(|pending| pending.identity.room == hand.room)
        {
            return Err(crate::ws::commands::ActorError::Invariant);
        }
        if let Some(retained) = self
            .planning
            .iter()
            .find(|retained| retained.room == hand.room)
        {
            if *retained != hand {
                return Err(crate::ws::commands::ActorError::Invariant);
            }
        } else {
            self.planning.push(hand);
        }
        Ok(())
    }

    pub(in crate::ws) fn record(
        &mut self,
        completion: PendingCompletion,
    ) -> Result<(), crate::ws::commands::ActorError> {
        if self.planning.iter().any(|hand| {
            hand.room == completion.identity.room
                && hand.hand != completion.identity.outcome.hand_id()
        }) {
            return Err(crate::ws::commands::ActorError::Invariant);
        }
        let room = completion.identity.room;
        if let Some(pending) = self
            .pending
            .iter_mut()
            .find(|pending| pending.identity.room == completion.identity.room)
        {
            if pending.identity != completion.identity {
                return Err(crate::ws::commands::ActorError::Invariant);
            }
            // Once frozen, neither a failed enqueue nor a retry may replace the payload.
            if pending.frozen_hand.is_none() {
                pending.frozen_hand = completion.frozen_hand;
            }
        } else {
            self.pending.push(completion);
        }
        self.planning.retain(|hand| hand.room != room);
        Ok(())
    }

    pub(in crate::ws) fn unresolved(&self) -> Result<(), RuntimeError> {
        let frozen: Vec<_> = self
            .pending
            .iter()
            .filter_map(|pending| pending.frozen_hand.clone())
            .collect();
        let outcomes: Vec<_> = self
            .pending
            .iter()
            .filter(|pending| pending.frozen_hand.is_none())
            .map(|pending| pending.identity)
            .collect();
        if !self.planning.is_empty() {
            Err(RuntimeError::UnresolvedPlanning {
                hands: self.planning.clone(),
                outcomes,
                frozen,
            })
        } else if !outcomes.is_empty() {
            Err(RuntimeError::UnresolvedUnfrozen { outcomes, frozen })
        } else if !frozen.is_empty() {
            Err(RuntimeError::Unresolved(frozen))
        } else {
            Ok(())
        }
    }

    pub(super) fn retains(&self, room: RoomIdentity) -> bool {
        self.pending
            .iter()
            .any(|pending| pending.identity.room == room)
            || self.planning.iter().any(|hand| hand.room == room)
    }
}

#[derive(Debug)]
pub(super) struct Durable {
    pub sender: Option<mpsc::Sender<SettlementRequest>>,
    pub clock: Arc<dyn Clock>,
    pub ledger: Arc<Mutex<Ledger>>,
}

impl RoomRuntime {
    /// Forwards frozen completions through one bounded ingress to the shared writer.
    /// Manual runtimes created with `start` retain their trusted settlement API.
    #[must_use]
    pub fn start_durable(
        registry: RoomRegistry,
        client: PersistenceClient,
        clock: Arc<dyn Clock>,
    ) -> (RoomService, Self) {
        let (sender, receiver) = mpsc::channel(CAPACITY);
        let ledger = Arc::new(Mutex::new(Ledger::new(receiver)));
        let worker = tokio::spawn(forward(Arc::clone(&ledger), client));
        Self::start_owned(
            registry,
            State {
                durable: Some(Durable {
                    sender: Some(sender),
                    clock,
                    ledger,
                }),
                ..State::default()
            },
            Some(worker),
        )
    }
}

pub(super) type Worker = JoinHandle<Result<(), RuntimeError>>;

async fn forward(
    ledger: Arc<Mutex<Ledger>>,
    client: PersistenceClient,
) -> Result<(), RuntimeError> {
    loop {
        // poll_recv registers a waker; there is no timer or busy polling here.
        let request = std::future::poll_fn(|context| {
            let Ok(mut ledger) = ledger.lock() else {
                return Poll::Ready(Err(RuntimeError::Stopped));
            };
            match ledger.receiver.poll_recv(context) {
                Poll::Ready(Some(request)) => Poll::Ready(Ok(Some(request))),
                Poll::Ready(None) => Poll::Ready(Ok(None)),
                Poll::Pending => Poll::Pending,
            }
        })
        .await?;
        let Some(request) = request else { break };
        let hand = Arc::clone(request.frozen_hand().ok_or(RuntimeError::Stopped)?);
        let succeeded = match client.try_submit(Arc::clone(&hand)) {
            Ok(submission) => submission.wait().await.is_ok_and(|receipt| {
                receipt.identity() == hand.identity() && receipt.metadata() == hand.metadata()
            }),
            Err(_) => false,
        };
        if succeeded {
            ledger
                .lock()
                .map_err(|_| RuntimeError::Stopped)?
                .pending
                .retain(|pending| {
                    !pending.frozen_hand.as_ref().is_some_and(|pending| {
                        pending.identity() == hand.identity()
                            && pending.metadata() == hand.metadata()
                    })
                });
            // A retired actor needs no delivery; the exact durable receipt still resolved its work.
            let _delivered = request.acknowledge(hand.identity());
        } else {
            // The writer has finished this attempt (or never accepted it). Keep the frozen
            // hand even when failure reaches a live actor: only an exact retry clears it.
            let _delivered = request.fail();
        }
    }
    Ok(())
}
