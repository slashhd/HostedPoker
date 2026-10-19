use crate::{engine::ids::PlayerId, protocol::errors::ProtocolError};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::{
    sync::{OwnedSemaphorePermit, Semaphore},
    time::Instant,
};

#[derive(Debug)]
struct PrincipalBudget {
    sockets: usize,
    available: Duration,
    updated: Instant,
}

#[derive(Debug, Clone)]
pub(super) struct Budgets {
    global: Arc<Semaphore>,
    principals: Arc<Mutex<HashMap<PlayerId, PrincipalBudget>>>,
}

impl Default for Budgets {
    fn default() -> Self {
        Self {
            global: Arc::new(Semaphore::new(512)),
            principals: Arc::default(),
        }
    }
}

impl Budgets {
    pub fn reserve(&self, player: PlayerId) -> Result<Reservation, ProtocolError> {
        let permit = Arc::clone(&self.global)
            .try_acquire_owned()
            .map_err(|_| ProtocolError::RateLimited {})?;
        let mut principals = self
            .principals
            .lock()
            .map_err(|_| ProtocolError::Internal {})?;
        let now = Instant::now();
        principals.retain(|_, budget| {
            budget.sockets > 0 || now.duration_since(budget.updated) < Duration::from_secs(60)
        });
        if principals.len() >= 4096 && !principals.contains_key(&player) {
            return Err(ProtocolError::RateLimited {});
        }
        let budget = principals.entry(player).or_insert(PrincipalBudget {
            sockets: 0,
            available: Duration::from_secs(6),
            updated: now,
        });
        if budget.sockets == 2 {
            return Err(ProtocolError::RateLimited {});
        }
        budget.sockets += 1;
        Ok(Reservation {
            budgets: self.clone(),
            player,
            _permit: permit,
        })
    }
}

#[derive(Debug)]
pub(super) struct Reservation {
    budgets: Budgets,
    player: PlayerId,
    _permit: OwnedSemaphorePermit,
}

impl Reservation {
    pub fn consume(&self) -> Result<(), ProtocolError> {
        let mut principals = self
            .budgets
            .principals
            .lock()
            .map_err(|_| ProtocolError::Internal {})?;
        let budget = principals
            .get_mut(&self.player)
            .ok_or(ProtocolError::Internal {})?;
        let now = Instant::now();
        budget.available =
            (budget.available + now.duration_since(budget.updated)).min(Duration::from_secs(6));
        budget.updated = now;
        budget.available = budget
            .available
            .checked_sub(Duration::from_millis(600))
            .ok_or(ProtocolError::RateLimited {})?;
        drop(principals);
        Ok(())
    }
}

impl Drop for Reservation {
    fn drop(&mut self) {
        let mut principals = match self.budgets.principals.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        if let Some(budget) = principals.get_mut(&self.player) {
            budget.sockets -= 1;
        }
    }
}

#[cfg(test)]
#[path = "socket_budget_tests.rs"]
mod tests;
