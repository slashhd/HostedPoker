//! A trusted dependency seam, not the database retry policy or coordinator.

use crate::engine::outcome::{OutcomeIdentity, PendingOutcome};
use tokio::sync::oneshot;

/// Immutable card-free work delivered only to the actor's startup owner.
#[derive(Debug)]
pub struct SettlementRequest {
    pub(super) outcome: PendingOutcome,
    pub(super) reply: oneshot::Sender<OutcomeIdentity>,
}

impl SettlementRequest {
    /// Exact frozen accounting to submit to the shared persistence service.
    #[must_use]
    pub const fn outcome(&self) -> &PendingOutcome {
        &self.outcome
    }

    /// Returns a trusted durable-success receipt. Never call before storage succeeds.
    /// A wrong identity cannot commit the actor's outcome. Dropping the request
    /// leaves the hand settling; retry policy belongs to the persistence integration.
    #[must_use]
    pub fn acknowledge(self, identity: OutcomeIdentity) -> bool {
        self.reply.send(identity).is_ok()
    }
}
