use super::{CommitReceipt, CompletionHooks, ReliableCompletion, WriteError, transaction};
use crate::db::{Database, hands::FrozenHand};
use std::{sync::Arc, time::Duration};
use tokio::{
    sync::{mpsc, oneshot},
    task::JoinHandle,
};

const CAPACITY: usize = 256;
const RETRY_DELAYS: [Duration; 6] = [
    Duration::from_millis(100),
    Duration::from_millis(250),
    Duration::from_millis(500),
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(5),
];

/// Failed completion retains the original input for operator-approved resume.
#[derive(Debug, thiserror::Error)]
#[error("completed-hand persistence failed after {attempts} attempts: {cause}")]
pub struct PersistenceFailure {
    /// The same immutable input must be resubmitted, never a reconstructed hand.
    pub hand: Arc<FrozenHand>,
    /// Sanitized typed reason; inspect sources only in server diagnostics.
    pub cause: WriteError,
    /// One initial attempt plus at most six retries.
    pub attempts: u8,
}

/// Admission failed without accepting any work.
#[derive(Debug, thiserror::Error)]
pub enum SubmitError {
    /// Shared queue already holds 256 pending writes; retain and retry later.
    #[error("completion queue is full")]
    Full(Arc<FrozenHand>),
    /// Coordinator is shutting down or has stopped.
    #[error("completion writer is closed")]
    Closed(Arc<FrozenHand>),
}

#[derive(Debug)]
struct Job {
    hand: Arc<FrozenHand>,
    reply: oneshot::Sender<Result<CommitReceipt, PersistenceFailure>>,
}

/// Accepted work's reply. Dropping it never cancels the writer-owned transaction.
#[derive(Debug)]
pub struct Submission {
    hand: Arc<FrozenHand>,
    reply: oneshot::Receiver<Result<CommitReceipt, PersistenceFailure>>,
}

impl Submission {
    /// Waits outside the room mutation loop; forward the result through an actor command.
    /// # Errors
    /// Returns a typed pause/failure retaining the frozen input, including worker failure.
    /// # Cancel Safety
    /// Cancellation only drops the receiver. Accepted work and retries continue.
    pub async fn wait(self) -> Result<CommitReceipt, PersistenceFailure> {
        self.reply.await.unwrap_or_else(|_| {
            Err(PersistenceFailure {
                hand: self.hand,
                cause: WriteError::WorkerUnavailable,
                attempts: 0,
            })
        })
    }
}

/// Clone this handle for all rooms; it always addresses the same bounded queue.
#[derive(Debug, Clone)]
pub struct PersistenceClient {
    sender: mpsc::Sender<Job>,
}

impl PersistenceClient {
    /// Nonblocking admission lets actors keep serving snapshots while storage waits.
    /// # Errors
    /// Returns the unchanged input when the queue is full or closed; nothing was accepted.
    pub fn try_submit(&self, hand: Arc<FrozenHand>) -> Result<Submission, SubmitError> {
        let (sender, receiver) = oneshot::channel();
        let job = Job {
            hand: Arc::clone(&hand),
            reply: sender,
        };
        self.sender.try_send(job).map_err(|error| match error {
            mpsc::error::TrySendError::Full(job) => SubmitError::Full(job.hand),
            mpsc::error::TrySendError::Closed(job) => SubmitError::Closed(job.hand),
        })?;
        Ok(Submission {
            hand,
            reply: receiver,
        })
    }
}

/// Service-owned supervisor. Construct once with the shared database, not per room.
///
/// Dropping the owner closes admission and lets already accepted jobs drain; it does
/// not abort the worker. Explicit shutdown also observes task failure/completion.
#[derive(Debug)]
pub struct PersistenceCoordinator {
    client: PersistenceClient,
    stop: oneshot::Sender<()>,
    worker: JoinHandle<()>,
}

impl PersistenceCoordinator {
    /// Starts the single shared production writer on the current Tokio runtime.
    #[must_use]
    pub fn start(database: Database) -> Self {
        Self::with_hooks(database, ReliableCompletion)
    }

    /// Starts a writer with a trusted test adapter around real SQLite transaction stages.
    #[must_use]
    pub fn with_hooks(database: Database, hooks: impl CompletionHooks) -> Self {
        let (sender, mut receiver) = mpsc::channel::<Job>(CAPACITY);
        let (stop, mut stopping) = oneshot::channel();
        let worker = tokio::spawn(async move {
            loop {
                let job = tokio::select! {
                    biased;
                    _ = &mut stopping => { receiver.close(); break; }
                    job = receiver.recv() => match job { Some(job) => job, None => return },
                };
                finish(&database, job, &hooks).await;
            }
            while let Some(job) = receiver.recv().await {
                finish(&database, job, &hooks).await;
            }
        });
        Self {
            client: PersistenceClient { sender },
            stop,
            worker,
        }
    }

    /// Shares admission with a room without creating a pool, writer or queue.
    #[must_use]
    pub fn client(&self) -> PersistenceClient {
        self.client.clone()
    }

    /// Closes admission and drains accepted work. The service owns its shutdown deadline.
    /// # Errors
    /// Returns a worker panic/cancellation; it is never a successful durability receipt.
    /// # Cancel Safety
    /// Dropping this wait detaches, rather than aborts, the draining worker.
    pub async fn shutdown(self) -> Result<(), tokio::task::JoinError> {
        drop(self.stop);
        self.worker.await
    }
}

async fn finish(database: &Database, job: Job, hooks: &impl CompletionHooks) {
    let mut delays = RETRY_DELAYS.into_iter();
    let mut attempts = 0;
    let result = loop {
        attempts += 1;
        match transaction::commit(database, &job.hand, hooks).await {
            Ok(receipt) => break Ok(receipt),
            Err(cause) => {
                if cause.retryable()
                    && let Some(delay) = delays.next()
                {
                    hooks.wait_before_retry(delay).await;
                    continue;
                }
                break Err(PersistenceFailure {
                    hand: job.hand,
                    cause,
                    attempts,
                });
            }
        }
    };
    match job.reply.send(result) {
        Ok(()) | Err(_) => {}
    }
}
