use std::{sync::Arc, time::Duration};
use tokio::sync::watch;

use super::{Clock, Principal};
use crate::engine::ids::RoomId;

#[derive(Debug, Clone, Copy)]
pub(super) struct LeaseStatus {
    pub expires: i64,
    pub revoked: bool,
}

/// Live session authority for sockets; closure, expiry and revocation all deny use.
#[derive(Debug, Clone)]
pub struct SessionLease {
    pub(super) status: watch::Receiver<LeaseStatus>,
    pub(super) clock: Arc<dyn Clock>,
    pub(super) principal: Principal,
}

impl SessionLease {
    /// Public identity metadata. Check validity before every protected action.
    #[must_use]
    pub const fn principal(&self) -> &Principal {
        &self.principal
    }

    /// Tests authority without trusting receipt-time authentication forever.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let status = *self.status.borrow();
        self.status.has_changed().is_ok()
            && !status.revoked
            && self.clock.now().is_ok_and(|now| now.0 < status.expires)
    }

    /// Waits for logout, rotation, expiry, supervisor failure or shutdown.
    pub async fn revoked(&mut self) {
        while self.is_valid() {
            let deadline = self.status.borrow().expires;
            let Ok(now) = self.clock.now() else {
                return;
            };
            let Ok(seconds) = u64::try_from(deadline - now.0) else {
                return;
            };
            tokio::select! {
                changed = self.status.changed() => { if changed.is_err() { return; } },
                () = tokio::time::sleep(Duration::from_secs(seconds)) => {},
            }
        }
    }
}

/// Owned membership reservation. The room actor retains it until actual seat release.
/// Dropping a socket must NOT drop the actor's reservation or frozen participant facts.
#[derive(Debug, Clone)]
pub struct SeatLease {
    pub(super) _marker: Arc<()>,
    pub(super) principal: Principal,
    pub(super) room: RoomId,
}

impl SeatLease {
    /// Session-derived identity to freeze into the room participant mapping.
    #[must_use]
    pub const fn principal(&self) -> &Principal {
        &self.principal
    }

    /// Room that exclusively owns this principal's seat.
    #[must_use]
    pub const fn room(&self) -> RoomId {
        self.room
    }
}
