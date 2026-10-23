use super::{Broker, CommandId, Delivery, RoomRegistry};
use crate::protocol::{
    dto::{counts::V1, views::LobbySnapshot},
    events::{CommandStatus, ServerMessage},
};
use crate::ws::lobby_parts::{LobbyBatch, LobbyEvent};
use std::{sync::Arc, time::Duration};

pub(super) fn run(registry: &RoomRegistry) -> impl Future<Output = ()> + Send + 'static {
    let owner = Arc::downgrade(&registry.lobby);
    let state = Arc::downgrade(&registry.state);
    let jobs = Arc::downgrade(&registry.jobs);
    let database = registry.database.clone();
    let auth = registry.auth.clone();
    let mut changed = registry.lobby.changed.subscribe();
    async move {
        let mut published = None;
        while changed.changed().await.is_ok() {
            let (Some(lobby), Some(state), Some(jobs)) =
                (owner.upgrade(), state.upgrade(), jobs.upgrade())
            else {
                return;
            };
            let registry = RoomRegistry {
                lobby,
                state,
                jobs,
                database: database.clone(),
                auth: auth.clone(),
            };
            let subscribers = registry.lobby.take();
            if subscribers.is_empty() {
                continue;
            }
            let snapshot = capture(&registry, &subscribers).await;
            match snapshot {
                Some(snapshot) => {
                    let content = serde_json::to_vec(&snapshot.rooms);
                    let Ok(content) = content else {
                        registry.lobby.fail(subscribers);
                        continue;
                    };
                    let updated = published.as_ref() != Some(&content);
                    if !fanout(&snapshot, &subscribers, updated) {
                        registry.lobby.fail(subscribers);
                        continue;
                    }
                    registry.lobby.complete(&subscribers);
                    published = Some(content);
                }
                None => registry.lobby.fail(subscribers),
            }
        }
    }
}

type Recipients = [(Arc<Delivery>, Vec<CommandId>)];

async fn capture(registry: &RoomRegistry, subscribers: &Recipients) -> Option<LobbySnapshot> {
    for attempt in 0..4 {
        for (source, _) in subscribers {
            if !source.is_open() {
                source.close();
                continue;
            }
            match registry.lobby_snapshot(&source.session).await {
                Ok(snapshot) => return Some(snapshot),
                Err(_) if !source.session.is_valid() => {
                    source.close();
                }
                Err(_) => break,
            }
        }
        if attempt < 3 {
            tokio::time::sleep(Duration::from_millis(100 * (attempt + 1))).await;
        }
    }
    None
}

fn fanout(snapshot: &LobbySnapshot, subscribers: &Recipients, updated: bool) -> bool {
    let (Ok(initial), Ok(update)) = (
        LobbyBatch::new(snapshot, LobbyEvent::Snapshot),
        LobbyBatch::new(snapshot, LobbyEvent::Updated),
    ) else {
        return false;
    };
    for (delivery, commands) in subscribers {
        if !delivery.is_open() {
            delivery.close();
            continue;
        }
        if !commands.is_empty() {
            delivery.push_lobby(&initial);
            for command in commands {
                delivery.push(&ServerMessage::CommandResult {
                    protocol_version: V1,
                    command_id: *command,
                    revision: snapshot.revision,
                    status: CommandStatus::Accepted {},
                });
            }
        } else if updated {
            delivery.push_lobby(&update);
        }
    }
    true
}

impl Broker {
    pub(super) fn complete(&self, subscribers: &Recipients) {
        let Ok(mut state) = self.lock_state() else {
            for (delivery, _) in subscribers {
                delivery.close();
            }
            return;
        };
        for subscriber in &mut state.subscribers {
            if subscribers
                .iter()
                .any(|(delivery, _)| subscriber.delivery.ptr_eq(&Arc::downgrade(delivery)))
            {
                subscriber.in_flight = 0;
                subscriber.initialized = true;
            }
        }
    }

    pub(super) fn fail(&self, mut subscribers: Vec<(Arc<Delivery>, Vec<CommandId>)>) {
        {
            let Ok(mut state) = self.lock_state() else {
                for (delivery, _) in &subscribers {
                    delivery.close();
                }
                return;
            };
            for (delivery, commands) in &mut subscribers {
                state.subscribers.retain_mut(|subscriber| {
                    if subscriber.delivery.ptr_eq(&Arc::downgrade(delivery)) {
                        commands.append(&mut subscriber.pending);
                        subscriber.in_flight = 0;
                        subscriber.initialized
                    } else {
                        true
                    }
                });
            }
        }
        for (delivery, commands) in subscribers {
            if commands.is_empty() {
                delivery.push(&ServerMessage::Error {
                    protocol_version: V1,
                    error: crate::protocol::errors::ProtocolError::RoomUnavailable {},
                });
            }
            for command in commands {
                delivery.push(&ServerMessage::CommandResult {
                    protocol_version: V1,
                    command_id: command,
                    revision: crate::engine::money::Revision::new(0).into(),
                    status: CommandStatus::Rejected {
                        error: crate::protocol::errors::ProtocolError::RoomUnavailable {},
                    },
                });
            }
        }
    }
}
