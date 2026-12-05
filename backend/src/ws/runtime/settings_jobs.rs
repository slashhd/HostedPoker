use super::super::{
    delivery::Delivery,
    ingress::MembershipIdentity,
    wire_settings::{WireSettingsJobLease, WorkerControl},
};
use std::{
    sync::{Arc, Weak},
    thread::JoinHandle,
};

#[derive(Debug)]
pub(super) struct SettingsJob {
    pub worker: Option<JoinHandle<()>>,
    pub control: Option<WorkerControl>,
    pub lease: Weak<WireSettingsJobLease>,
    pub delivery: Weak<Delivery>,
    pub identity: MembershipIdentity,
}

impl SettingsJob {
    pub fn new(
        lease: &Arc<WireSettingsJobLease>,
        delivery: &Arc<Delivery>,
        identity: MembershipIdentity,
    ) -> Self {
        Self {
            worker: None,
            control: None,
            lease: Arc::downgrade(lease),
            delivery: Arc::downgrade(delivery),
            identity,
        }
    }

    pub fn cancel(&self) {
        if let Some(control) = &self.control {
            control.cancel();
        }
        if let Some(delivery) = self.delivery.upgrade() {
            delivery.close_settings_binding(self.identity);
        }
    }
}

pub(super) fn take_finished(jobs: &mut Vec<SettingsJob>) -> Vec<JoinHandle<()>> {
    let mut finished = Vec::new();
    for job in &mut *jobs {
        if job.worker.as_ref().is_some_and(JoinHandle::is_finished)
            && let Some(worker) = job.worker.take()
        {
            finished.push(worker);
        }
    }
    jobs.retain(|job| job.worker.is_some() || job.lease.strong_count() > 0);
    finished
}

pub(super) fn join_all(
    workers: impl IntoIterator<Item = JoinHandle<()>>,
) -> Result<(), crate::ws::commands::ActorError> {
    let mut healthy = true;
    for worker in workers {
        if worker.join().is_err() {
            healthy = false;
        }
    }
    if healthy {
        Ok(())
    } else {
        Err(crate::ws::commands::ActorError::Invariant)
    }
}
