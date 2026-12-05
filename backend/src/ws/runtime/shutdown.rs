use super::{RoomRuntime, RuntimeError, settings_jobs};
use crate::ws::{commands::ActorError, settlement_port::SettlementRequest};

impl RoomRuntime {
    /// Stops actors and joins CPU workers before draining accepted durable completions.
    /// Manual mode returns requests to its trusted owner without acknowledging them.
    /// # Errors
    /// Reports unresolved completions, drain timeout, or actor/task/worker failure.
    /// # Cancel Safety
    /// Before the first await all gates are cancelled, workers joined and actors aborted.
    pub async fn shutdown(&mut self) -> Result<Vec<SettlementRequest>, RuntimeError> {
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(30);
        self.slots.close();
        let (jobs, mut tasks, poisoned) = {
            let (mut state, poisoned) = match self.state.lock() {
                Ok(state) => (state, false),
                Err(poisoned) => (poisoned.into_inner(), true),
            };
            for job in &state.settings_jobs {
                job.cancel();
            }
            #[cfg(test)]
            if let Some(probe) = &state.probe {
                probe.stop();
            }
            state.tasks.abort_all();
            (
                std::mem::take(&mut state.settings_jobs),
                std::mem::take(&mut state.tasks),
                poisoned,
            )
        };
        let joined = settings_jobs::join_all(jobs.into_iter().filter_map(|job| job.worker));
        let mut failure = if poisoned {
            Some(RuntimeError::Actor(ActorError::Invariant))
        } else {
            joined.err().map(RuntimeError::Actor)
        };
        while let Some(result) = tasks.join_next().await {
            match result {
                Ok(Ok(())) => {}
                Ok(Err(error)) => failure = Some(RuntimeError::Actor(error)),
                Err(error) if error.is_cancelled() => {}
                Err(error) => failure = Some(RuntimeError::Task(error)),
            }
        }
        let mut pending = Vec::new();
        {
            let mut state = match self.state.lock() {
                Ok(state) => state,
                Err(poisoned) => poisoned.into_inner(),
            };
            // Every actor sender is now gone. Closing the root permits full ingress drain.
            if let Some(durable) = &mut state.durable {
                drop(durable.sender.take());
            }
            for entry in &mut state.entries {
                while let Ok(request) = entry.settlements.try_recv() {
                    pending.push(request);
                }
            }
            state.entries.clear();
            drop(state);
        }
        if let Some(worker) = &mut self.durable_worker {
            match tokio::time::timeout_at(deadline, worker).await {
                Ok(result) => {
                    self.durable_worker = None;
                    // Durability failure takes priority but never skips actor draining.
                    result??;
                }
                Err(_) => return Err(RuntimeError::DrainTimeout),
            }
        }
        if let Some(durable) = &self.lock()?.durable {
            durable
                .ledger
                .lock()
                .map_err(|_| RuntimeError::Stopped)?
                .unresolved()?;
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(RuntimeError::DrainTimeout);
        }
        failure.map_or(Ok(pending), Err)
    }
}

impl Drop for RoomRuntime {
    fn drop(&mut self) {
        self.slots.close();
        let jobs = {
            let mut state = match self.state.lock() {
                Ok(state) => state,
                Err(poisoned) => poisoned.into_inner(),
            };
            for job in &state.settings_jobs {
                job.cancel();
            }
            #[cfg(test)]
            if let Some(probe) = &state.probe {
                probe.stop();
            }
            state.tasks.abort_all();
            state.entries.clear();
            std::mem::take(&mut state.settings_jobs)
        };
        drop(settings_jobs::join_all(
            jobs.into_iter().filter_map(|job| job.worker),
        ));
    }
}
