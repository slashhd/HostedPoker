use super::{delivery::Delivery, registry::RoomRegistry};
use crate::protocol::{
    dto::{counts::V1, scalars::CommandId},
    errors::ProtocolError,
    events::{CommandStatus, ServerMessage},
};
use std::sync::{Arc, Mutex, Weak};
use tokio::{sync::watch, task::AbortHandle};

mod producer;
#[cfg(test)]
mod tests;

const SUBSCRIBERS: usize = 512;
const PENDING: usize = 16;

#[derive(Debug)]
struct Subscriber {
    delivery: Weak<Delivery>,
    pending: Vec<CommandId>,
    in_flight: usize,
    initialized: bool,
}

#[derive(Debug, Default)]
struct State {
    subscribers: Vec<Subscriber>,
    task: Option<AbortHandle>,
}

#[derive(Debug)]
pub(super) struct Broker {
    state: Mutex<State>,
    changed: watch::Sender<()>,
}

impl Default for Broker {
    fn default() -> Self {
        Self {
            state: Mutex::default(),
            changed: watch::channel(()).0,
        }
    }
}

impl Broker {
    pub(super) fn notify(&self) {
        self.changed.send_replace(());
    }

    fn lock_state(&self) -> Result<std::sync::MutexGuard<'_, State>, ProtocolError> {
        match self.state.lock() {
            Ok(state) => Ok(state),
            Err(poisoned) => {
                let mut state = poisoned.into_inner();
                for subscriber in state.subscribers.drain(..) {
                    if let Some(delivery) = subscriber.delivery.upgrade() {
                        delivery.close();
                    }
                }
                Err(ProtocolError::Internal {})
            }
        }
    }

    fn take(&self) -> Vec<(Arc<Delivery>, Vec<CommandId>)> {
        let Ok(mut state) = self.lock_state() else {
            return Vec::new();
        };
        state.subscribers.retain(|subscriber| {
            subscriber.delivery.upgrade().is_some_and(|delivery| {
                if delivery.is_open() {
                    true
                } else {
                    delivery.close();
                    false
                }
            })
        });
        state
            .subscribers
            .iter_mut()
            .filter_map(|subscriber| {
                subscriber.delivery.upgrade().map(|delivery| {
                    subscriber.in_flight = subscriber.pending.len();
                    (delivery, std::mem::take(&mut subscriber.pending))
                })
            })
            .collect()
    }
}

impl Drop for Broker {
    fn drop(&mut self) {
        let state = match self.state.get_mut() {
            Ok(state) => state,
            Err(poisoned) => poisoned.into_inner(),
        };
        if let Some(task) = state.task.take() {
            task.abort();
        }
        for subscriber in &state.subscribers {
            if let Some(delivery) = subscriber.delivery.upgrade() {
                delivery.close();
            }
        }
    }
}

impl RoomRegistry {
    pub(super) fn subscribe_lobby(&self, command: CommandId, delivery: &Arc<Delivery>) {
        let result = self.register_lobby(command, delivery);
        if let Err(error) = result {
            delivery.push(&ServerMessage::CommandResult {
                protocol_version: V1,
                command_id: command,
                revision: crate::engine::money::Revision::new(0).into(),
                status: CommandStatus::Rejected { error },
            });
        }
    }

    fn register_lobby(
        &self,
        command: CommandId,
        delivery: &Arc<Delivery>,
    ) -> Result<(), ProtocolError> {
        if !delivery.is_open() {
            return Err(ProtocolError::Unauthorized {});
        }
        let mut state = self.lobby.lock_state()?;
        state.subscribers.retain(|subscriber| {
            subscriber.delivery.upgrade().is_some_and(|delivery| {
                if delivery.is_open() {
                    true
                } else {
                    delivery.close();
                    false
                }
            })
        });
        let weak = Arc::downgrade(delivery);
        if let Some(subscriber) = state
            .subscribers
            .iter_mut()
            .find(|subscriber| subscriber.delivery.ptr_eq(&weak))
        {
            if subscriber.pending.len() + subscriber.in_flight >= PENDING {
                return Err(ProtocolError::RateLimited {});
            }
            subscriber.pending.push(command);
        } else {
            if state.subscribers.len() >= SUBSCRIBERS {
                return Err(ProtocolError::RateLimited {});
            }
            state.subscribers.push(Subscriber {
                delivery: weak,
                pending: vec![command],
                in_flight: 0,
                initialized: false,
            });
        }
        if state.task.is_none() {
            let task = tokio::spawn(producer::run(self));
            state.task = Some(task.abort_handle());
        }
        drop(state);
        self.lobby.notify();
        Ok(())
    }
}
