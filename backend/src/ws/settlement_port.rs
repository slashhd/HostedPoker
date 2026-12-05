//! A trusted dependency seam, not the database retry policy or coordinator.

use crate::db::hands::FrozenHand;
use crate::engine::outcome::{OutcomeIdentity, PendingOutcome};
use std::sync::Arc;
use tokio::sync::oneshot;

/// Immutable card-free work delivered only to the actor's startup owner.
/// Each request permits exactly one terminal report.
///
/// ```compile_fail,E0382
/// use openholdem_backend::ws::settlement_port::SettlementRequest;
/// fn report_twice(request: SettlementRequest) {
///     let identity = request.outcome().identity();
///     let _delivered = request.fail();
///     let _duplicate = request.acknowledge(identity);
/// }
/// ```
#[derive(Debug)]
pub struct SettlementRequest {
    pub(super) outcome: PendingOutcome,
    pub(super) frozen_hand: Option<Arc<FrozenHand>>,
    pub(super) reply: oneshot::Sender<SettlementReceipt>,
}

#[derive(Debug)]
pub(super) enum SettlementReceipt {
    Succeeded(OutcomeIdentity),
    Failed,
}

impl SettlementRequest {
    /// Actor-owned durable write input, absent for trusted manual attachments.
    pub(crate) const fn frozen_hand(&self) -> Option<&Arc<FrozenHand>> {
        self.frozen_hand.as_ref()
    }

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
        self.reply
            .send(SettlementReceipt::Succeeded(identity))
            .is_ok()
    }

    /// Reports explicit terminal failure, allowing authorized manual identical retry.
    /// The attempt must no longer own active persistence work. A true return means
    /// delivery only, not actor processing; dropping a request is not failure.
    #[must_use]
    pub fn fail(self) -> bool {
        self.reply.send(SettlementReceipt::Failed).is_ok()
    }
}
