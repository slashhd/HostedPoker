use super::{
    database_support::TemporaryDatabase,
    support::{TestResult, mixed, seed, totals},
};
use openholdem_backend::db::{
    Database,
    persistence::{
        CommitStatus, CompletionHooks, PersistenceCoordinator, SubmitError, WriteError, WriteStage,
    },
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::sync::{Mutex, Notify, Semaphore};

#[derive(Debug, Clone)]
struct Gate {
    stage: WriteStage,
    entered: Arc<Notify>,
    release: Arc<Semaphore>,
}

impl Gate {
    fn at(stage: WriteStage) -> Self {
        Self {
            stage,
            entered: Arc::new(Notify::new()),
            release: Arc::new(Semaphore::new(0)),
        }
    }
}

impl CompletionHooks for Gate {
    async fn reach(&self, stage: WriteStage) -> Result<(), WriteError> {
        if stage == self.stage {
            self.entered.notify_one();
            self.release
                .acquire()
                .await
                .map_err(|_| WriteError::InjectedFailure)?
                .forget();
        }
        Ok(())
    }
}

#[tokio::test]
async fn cancelled_reply_and_owner_drop_drain_bounded_accepted_work() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    seed(&database).await?;
    let gate = Gate::at(WriteStage::BeforeCommit);
    let writer = PersistenceCoordinator::with_hooks(database.clone(), gate.clone());
    let client = writer.client();
    let first = client.try_submit(mixed(1000)?)?;
    gate.entered.notified().await;
    assert_eq!(totals(&database).await?, (0, 0, 0));
    let mut accepted = Vec::new();
    for _ in 0..256 {
        accepted.push(client.try_submit(mixed(1000)?)?);
    }
    assert!(matches!(
        client.try_submit(mixed(2000)?),
        Err(SubmitError::Full(_))
    ));

    drop(first);
    drop(writer);
    gate.release.add_permits(257);
    for submission in accepted {
        assert_eq!(
            submission.wait().await?.status(),
            CommitStatus::AlreadyCommitted
        );
    }

    assert_eq!(totals(&database).await?, (1, 4, 4));
    assert!(matches!(
        client.try_submit(mixed(2000)?),
        Err(SubmitError::Closed(_))
    ));
    database.pool().close().await;
    Ok(())
}

#[tokio::test]
async fn late_commit_ack_survives_request_task_cancellation() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    seed(&database).await?;
    let gate = Gate::at(WriteStage::AfterCommit);
    let writer = PersistenceCoordinator::with_hooks(database.clone(), gate.clone());
    let submission = writer.client().try_submit(mixed(1000)?)?;
    let request = tokio::spawn(submission.wait());
    gate.entered.notified().await;

    request.abort();
    assert!(request.await.is_err_and(|error| error.is_cancelled()));
    assert_eq!(totals(&database).await?, (1, 4, 4));
    gate.release.add_permits(1);
    writer.shutdown().await?;

    let writer = PersistenceCoordinator::start(database.clone());
    let receipt = writer.client().try_submit(mixed(1000)?)?.wait().await?;
    assert_eq!(receipt.status(), CommitStatus::AlreadyCommitted);
    assert_eq!(totals(&database).await?, (1, 4, 4));
    writer.shutdown().await?;
    database.pool().close().await;
    Ok(())
}

#[derive(Debug, Clone, Default)]
struct LostAcknowledgements {
    commits: Arc<AtomicUsize>,
    delays: Arc<Mutex<Vec<Duration>>>,
}

impl CompletionHooks for LostAcknowledgements {
    fn reach(
        &self,
        stage: WriteStage,
    ) -> impl std::future::Future<Output = Result<(), WriteError>> + Send {
        if stage == WriteStage::AfterCommit {
            self.commits.fetch_add(1, Ordering::SeqCst);
            return std::future::ready(Err(WriteError::AmbiguousAcknowledgement));
        }
        std::future::ready(Ok(()))
    }
    async fn wait_before_retry(&self, delay: Duration) {
        self.delays.lock().await.push(delay);
    }
}

#[tokio::test]
async fn exhausted_ambiguous_ack_retries_pause_with_same_input_for_resume() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    seed(&database).await?;
    let hooks = LostAcknowledgements::default();
    let hand = mixed(1000)?;
    let writer = PersistenceCoordinator::with_hooks(database.clone(), hooks.clone());

    let failure = writer
        .client()
        .try_submit(Arc::clone(&hand))?
        .wait()
        .await
        .err()
        .ok_or("expected retry exhaustion")?;

    assert!(matches!(
        failure.cause,
        WriteError::AmbiguousAcknowledgement
    ));
    assert_eq!(failure.attempts, 7);
    assert!(Arc::ptr_eq(&hand, &failure.hand));
    assert_eq!(hooks.commits.load(Ordering::SeqCst), 7);
    assert_eq!(
        *hooks.delays.lock().await,
        [100, 250, 500, 1000, 2000, 5000].map(Duration::from_millis)
    );
    assert_eq!(totals(&database).await?, (1, 4, 4));
    writer.shutdown().await?;
    let writer = PersistenceCoordinator::start(database.clone());
    assert_eq!(
        writer
            .client()
            .try_submit(failure.hand)?
            .wait()
            .await?
            .status(),
        CommitStatus::AlreadyCommitted
    );
    writer.shutdown().await?;
    database.pool().close().await;
    Ok(())
}

#[derive(Debug, Clone, Default)]
struct BusyWait {
    retry: Arc<Notify>,
    release: Arc<Notify>,
    delays: Arc<Mutex<Vec<Duration>>>,
}

impl CompletionHooks for BusyWait {
    fn reach(
        &self,
        _stage: WriteStage,
    ) -> impl std::future::Future<Output = Result<(), WriteError>> + Send {
        std::future::ready(Ok(()))
    }
    async fn wait_before_retry(&self, delay: Duration) {
        self.delays.lock().await.push(delay);
        self.retry.notify_one();
        self.release.notified().await;
    }
}

#[tokio::test]
async fn real_sqlite_busy_retries_after_external_writer_releases_lock() -> TestResult {
    let temporary = TemporaryDatabase::new()?;
    let database = Database::open(&temporary.path()).await?;
    seed(&database).await?;
    let mut connections = Vec::new();
    for _ in 0..4 {
        let mut connection = database.pool().acquire().await?;
        sqlx::query("PRAGMA busy_timeout = 1")
            .execute(&mut *connection)
            .await?;
        connections.push(connection);
    }
    drop(connections);
    let lock = database.pool().begin_with("BEGIN IMMEDIATE").await?;
    let hooks = BusyWait::default();
    let writer = PersistenceCoordinator::with_hooks(database.clone(), hooks.clone());

    let submission = writer.client().try_submit(mixed(1000)?)?;
    tokio::time::timeout(Duration::from_secs(10), hooks.retry.notified()).await?;
    lock.rollback().await?;
    hooks.release.notify_one();
    let receipt = submission.wait().await?;

    assert_eq!(receipt.status(), CommitStatus::Committed);
    assert_eq!(*hooks.delays.lock().await, [Duration::from_millis(100)]);
    assert_eq!(totals(&database).await?, (1, 4, 4));
    writer.shutdown().await?;
    database.pool().close().await;
    Ok(())
}
