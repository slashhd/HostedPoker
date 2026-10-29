use std::sync::{
    Arc, Condvar, Mutex,
    atomic::{AtomicBool, Ordering},
};
use tokio::sync::Notify;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stage {
    Queued,
    BeforeGate,
    Solver,
    AfterSend,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fault {
    None,
    Start,
    Failure,
    Panic,
    SenderLoss,
}

#[derive(Debug)]
pub(in crate::ws) struct Probe {
    stage: Stage,
    pub(super) fault: Fault,
    entered: AtomicBool,
    finished: AtomicBool,
    stopping: AtomicBool,
    completion: AtomicBool,
    registered: AtomicBool,
    pub(super) started: AtomicBool,
    pub released: AtomicBool,
    release: Mutex<bool>,
    wake: Condvar,
    event: Notify,
}

impl Probe {
    pub(super) fn new(stage: Stage, fault: Fault) -> Arc<Self> {
        Arc::new(Self {
            stage,
            fault,
            entered: AtomicBool::new(false),
            finished: AtomicBool::new(false),
            stopping: AtomicBool::new(false),
            completion: AtomicBool::new(false),
            registered: AtomicBool::new(false),
            started: AtomicBool::new(false),
            released: AtomicBool::new(false),
            release: Mutex::new(false),
            wake: Condvar::new(),
            event: Notify::new(),
        })
    }

    pub(super) fn hold(&self, stage: Stage) {
        if self.stage != stage {
            return;
        }
        self.entered.store(true, Ordering::Release);
        self.event.notify_waiters();
        let mut released = self
            .release
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        while !*released {
            released = self
                .wake
                .wait(released)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        drop(released);
    }

    pub fn release(&self) {
        *self
            .release
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = true;
        self.released.store(true, Ordering::Release);
        self.wake.notify_all();
        self.event.notify_waiters();
    }

    pub async fn entered(&self) {
        loop {
            let notified = self.event.notified();
            if self.entered.load(Ordering::Acquire) {
                return;
            }
            notified.await;
        }
    }

    pub async fn finished(&self) {
        loop {
            let notified = self.event.notified();
            if self.finished.load(Ordering::Acquire) {
                return;
            }
            notified.await;
        }
    }

    pub fn stop(&self) {
        self.stopping.store(true, Ordering::Release);
        self.event.notify_waiters();
    }

    pub async fn stopping(&self) {
        loop {
            let notified = self.event.notified();
            if self.stopping.load(Ordering::Acquire) {
                return;
            }
            notified.await;
        }
    }

    pub async fn before_completion(&self) {
        if self.stage != Stage::AfterSend {
            return;
        }
        self.completion.store(true, Ordering::Release);
        self.event.notify_waiters();
        loop {
            let notified = self.event.notified();
            if self.released.load(Ordering::Acquire) {
                return;
            }
            notified.await;
        }
    }

    pub fn register(&self) {
        self.registered.store(true, Ordering::Release);
        self.event.notify_waiters();
    }

    pub async fn registered(&self) {
        loop {
            let notified = self.event.notified();
            if self.registered.load(Ordering::Acquire) {
                return;
            }
            notified.await;
        }
    }

    pub async fn before_inbox(&self) {
        if self.stage != Stage::Queued {
            return;
        }
        self.entered.store(true, Ordering::Release);
        self.event.notify_waiters();
        loop {
            let notified = self.event.notified();
            if self.released.load(Ordering::Acquire) {
                return;
            }
            notified.await;
        }
    }

    pub async fn completion(&self) {
        loop {
            let notified = self.event.notified();
            if self.completion.load(Ordering::Acquire) {
                return;
            }
            notified.await;
        }
    }
}

pub(super) struct Finished(pub Arc<Probe>);
impl Drop for Finished {
    fn drop(&mut self) {
        self.0.finished.store(true, Ordering::Release);
        self.0.event.notify_waiters();
    }
}
