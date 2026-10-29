use super::{RoomRuntime, RuntimeError, settings_jobs};
use crate::ws::{commands::ActorError, settlement_port::SettlementRequest};

impl RoomRuntime {
    /// Stops actors, joins every CPU worker and returns unacknowledged settlement work.
    /// This is not durable draining; persistence acknowledgement remains separate.
    /// # Errors
    /// Reports actor/task/worker failure after all native workers have joined.
    /// # Cancel Safety
    /// Before the first await all gates are cancelled, workers joined and actors aborted.
    pub async fn shutdown(&mut self) -> Result<Vec<SettlementRequest>, RuntimeError> {
        self.slots.close();
        let (jobs, poisoned) = {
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
            (std::mem::take(&mut state.settings_jobs), poisoned)
        };
        let joined = settings_jobs::join_all(jobs.into_iter().filter_map(|job| job.worker));
        let mut failure = if poisoned {
            Some(RuntimeError::Actor(ActorError::Invariant))
        } else {
            joined.err().map(RuntimeError::Actor)
        };
        while let Some(result) = std::future::poll_fn(|context| {
            self.state.lock().map_or_else(
                |_| std::task::Poll::Ready(None),
                |mut state| state.tasks.poll_join_next(context),
            )
        })
        .await
        {
            match result {
                Ok(Ok(())) => {}
                Ok(Err(error)) => failure = Some(RuntimeError::Actor(error)),
                Err(error) if error.is_cancelled() => {}
                Err(error) => failure = Some(RuntimeError::Task(error)),
            }
        }
        let mut state = self.lock()?;
        if let Some(error) = failure {
            return Err(error);
        }
        let mut pending = Vec::new();
        for entry in &mut state.entries {
            while let Ok(request) = entry.settlements.try_recv() {
                pending.push(request);
            }
        }
        state.entries.clear();
        Ok(pending)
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
