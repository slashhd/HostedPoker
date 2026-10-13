//! Synchronous actor-owned game boundary. Implementations perform no I/O.

use super::{
    errors::EngineError,
    ids::PlayerId,
    outcome::{GameOutcome, OutcomeIdentity},
    participants::HandStart,
};

/// An actor owns one engine and serializes mutations; `Send` permits moving it.
///
/// Rejected mutations must leave state unchanged. Resolution is internal to legal
/// actions, never an orchestration command. No method exposes authoritative state.
pub trait GameEngine: Send {
    /// Validated game-specific action, with no client-supplied principal.
    type Action: Send;
    /// Recipient-safe projection, never the complete authoritative state.
    type View: Send;
    /// Game-specific discrete actions and exact amount bounds.
    type LegalActions: Send;
    /// Immutable prepared completion with a card-free accounting boundary.
    type Outcome: GameOutcome;

    /// Validates game eligibility and freezes dealt participant facts before play.
    /// # Errors
    /// Rejects invalid starts, failed entropy and any active or pending hand.
    fn start_hand(&mut self, start: HandStart) -> Result<(), EngineError>;

    /// Applies an authorized principal's action and progresses the game internally.
    /// # Errors
    /// Rejects unknown participants, illegal actions and out-of-phase requests.
    fn apply_action(&mut self, player: PlayerId, action: Self::Action) -> Result<(), EngineError>;

    /// Computes this participant's currently legal actions.
    /// # Errors
    /// Rejects unknown participants or phases without actions.
    fn legal_actions(&self, player: PlayerId) -> Result<Self::LegalActions, EngineError>;

    /// Projects only recipient-entitled data; pending winnings stay unpublished.
    /// # Errors
    /// Rejects a recipient for whom this engine cannot produce a view.
    fn project_for(&self, recipient: PlayerId) -> Result<Self::View, EngineError>;

    /// Borrows the exact immutable result for persistence, not transport broadcast.
    fn pending_outcome(&self) -> Option<&Self::Outcome>;

    /// Finalizes the exact prepared awards once, only after actor storage approval.
    /// # Errors
    /// Rejects wrong hand/hash identities, premature commits and repeated commits.
    fn commit_outcome(&mut self, identity: OutcomeIdentity) -> Result<(), EngineError>;
}
