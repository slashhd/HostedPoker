use openholdem_backend::db::persistence::{CompletionHooks, WriteError, WriteStage};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tokio::sync::{Notify, Semaphore};

#[derive(Clone)]
pub struct Gate {
    stage: WriteStage,
    entered: Arc<Notify>,
    pub release: Arc<Semaphore>,
}

impl Gate {
    pub fn at(stage: WriteStage) -> Self {
        Self {
            stage,
            entered: Arc::new(Notify::new()),
            release: Arc::new(Semaphore::new(0)),
        }
    }

    pub async fn entered(&self) -> Result<(), tokio::time::error::Elapsed> {
        tokio::time::timeout(Duration::from_secs(5), self.entered.notified()).await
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

#[derive(Clone)]
pub struct Ambiguous(pub Arc<AtomicBool>);

impl CompletionHooks for Ambiguous {
    fn reach(
        &self,
        stage: WriteStage,
    ) -> impl std::future::Future<Output = Result<(), WriteError>> + Send {
        std::future::ready(
            if stage == WriteStage::AfterCommit && self.0.load(Ordering::SeqCst) {
                Err(WriteError::AmbiguousAcknowledgement)
            } else {
                Ok(())
            },
        )
    }

    fn wait_before_retry(&self, _delay: Duration) -> impl std::future::Future<Output = ()> + Send {
        std::future::ready(())
    }
}

pub struct Reject;
impl CompletionHooks for Reject {
    fn reach(
        &self,
        _stage: WriteStage,
    ) -> impl std::future::Future<Output = Result<(), WriteError>> + Send {
        std::future::ready(Err(WriteError::InjectedFailure))
    }
}
