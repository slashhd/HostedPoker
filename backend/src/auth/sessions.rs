use sqlx::SqlitePool;
use std::{
    collections::HashMap,
    sync::{Arc, Weak},
};
use tokio::sync::{Semaphore, watch};

use super::{
    AuthError, Clock, Principal, RequestPolicy, SessionToken,
    leases::{LeaseStatus, SeatLease, SessionLease},
    limits::Limits,
    tokens::TokenHash,
};
use crate::engine::ids::{PlayerId, RoomId};

/// Session response; cookie and CSRF values are explicitly secret-bearing.
#[derive(Debug)]
pub struct Session {
    /// Cookie for transport; never send it in JSON or logs.
    pub token: SessionToken,
    /// None for pre-auth bootstrap sessions.
    pub principal: Option<Principal>,
}

pub(super) struct Record {
    pub principal: Option<Principal>,
    pub status: watch::Sender<LeaseStatus>,
}

impl Record {
    pub fn new(principal: Option<Principal>, expires: i64) -> Self {
        let (status, _) = watch::channel(LeaseStatus {
            expires,
            revoked: false,
        });
        Self { principal, status }
    }
}

pub(super) struct State {
    #[cfg(test)]
    pub after_commit: Option<CommitBarrier>,
    pub pool: SqlitePool,
    pub clock: Arc<dyn Clock>,
    pub policy: RequestPolicy,
    pub records: HashMap<TokenHash, Record>,
    pub seats: HashMap<PlayerId, (RoomId, Weak<()>)>,
    pub limits: Limits,
    pub permits: Arc<Semaphore>,
    pub dummy: String,
    pub healthy: bool,
}

#[cfg(test)]
pub(super) struct CommitBarrier {
    pub reached: tokio::sync::oneshot::Sender<()>,
    pub release: tokio::sync::oneshot::Receiver<()>,
}

impl State {
    pub fn fail_closed(&mut self) {
        self.healthy = false;
        self.permits.close();
        self.records.clear();
    }

    pub fn sweep(&mut self) -> Result<(), AuthError> {
        let now = self.clock.now()?.0;
        self.records
            .retain(|_, record| record.status.borrow().expires > now);
        self.seats
            .retain(|_, (_, marker)| marker.strong_count() > 0);
        Ok(())
    }

    pub fn ephemeral(&mut self, principal: Option<Principal>) -> Result<Session, AuthError> {
        self.sweep()?;
        let count = self
            .records
            .values()
            .filter(|record| !matches!(record.principal, Some(Principal::Registered { .. })))
            .count();
        if count >= 4096 {
            return Err(AuthError::Limited);
        }
        let token = SessionToken::generate()?;
        let lifetime = match principal {
            None => 600,
            Some(Principal::Guest { .. }) => 86_400,
            Some(Principal::Registered { .. }) => return Err(AuthError::Unavailable),
        };
        let expires = self.clock.now()?.0 + lifetime;
        self.insert(token.hash(), Record::new(principal.clone(), expires))?;
        Ok(Session { token, principal })
    }

    pub fn insert(&mut self, hash: TokenHash, record: Record) -> Result<(), AuthError> {
        if self.records.len() >= 8192 {
            return Err(AuthError::Limited);
        }
        self.records.insert(hash, record);
        Ok(())
    }

    pub async fn resolve(&mut self, token: &SessionToken) -> Result<Option<Principal>, AuthError> {
        self.sweep()?;
        let hash = token.hash();
        if let Some(record) = self.records.get(&hash) {
            match &record.principal {
                Some(Principal::Registered { .. }) => {}
                Some(Principal::Guest { .. }) | None => return Ok(record.principal.clone()),
            }
        }
        let now = self.clock.now()?.0;
        let stored = super::store::load(&self.pool, hash, now).await?;
        let Some(stored) = stored else {
            self.records.remove(&hash);
            return Err(AuthError::Session);
        };
        let expires = (now + 43_200).min(stored.absolute);
        super::store::touch(&self.pool, hash, (now, expires)).await?;
        match self.records.get_mut(&hash) {
            Some(record) => {
                record.status.send_replace(LeaseStatus {
                    expires,
                    revoked: false,
                });
            }
            None => self.insert(hash, Record::new(Some(stored.principal.clone()), expires))?,
        }
        Ok(Some(stored.principal))
    }

    pub async fn authenticate(&mut self, token: &SessionToken) -> Result<SessionLease, AuthError> {
        let principal = self.resolve(token).await?.ok_or(AuthError::Session)?;
        let record = self.records.get(&token.hash()).ok_or(AuthError::Session)?;
        Ok(SessionLease {
            principal,
            status: record.status.subscribe(),
            clock: Arc::clone(&self.clock),
        })
    }

    pub fn seated(&self, principal: Option<&Principal>) -> Result<(), AuthError> {
        if principal.is_some_and(|principal| {
            self.seats
                .get(&principal.player_id())
                .is_some_and(|(_, marker)| marker.strong_count() > 0)
        }) {
            return Err(AuthError::Seated);
        }
        Ok(())
    }

    pub async fn reserve(
        &mut self,
        token: &SessionToken,
        room: RoomId,
    ) -> Result<SeatLease, AuthError> {
        let principal = self.resolve(token).await?.ok_or(AuthError::Session)?;
        if let Some((existing, marker)) = self.seats.get(&principal.player_id())
            && let Some(marker) = marker.upgrade()
        {
            if *existing != room {
                return Err(AuthError::Seated);
            }
            return Ok(SeatLease {
                _marker: marker,
                principal,
                room,
            });
        }
        if self.seats.len() >= 1280 {
            return Err(AuthError::Limited);
        }
        let marker = Arc::new(());
        self.seats
            .insert(principal.player_id(), (room, Arc::downgrade(&marker)));
        Ok(SeatLease {
            _marker: marker,
            principal,
            room,
        })
    }
}

impl Drop for State {
    fn drop(&mut self) {
        self.fail_closed();
    }
}
