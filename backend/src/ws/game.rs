//! Minimal synchronous room integration for any game, without poker rules.

use crate::engine::{
    chips::Inventory,
    errors::EngineError,
    ids::{HandId, PlayerId},
    money::ChipAmount,
    participants::{HandStart, Participant},
    traits::GameEngine,
};

/// Auth-owned admission facts transferred into the engine exactly once.
#[derive(Debug, Clone)]
pub struct SeatGrant {
    /// Stable room seat, independent of a game's internal ordering.
    pub index: u32,
    /// Frozen authenticated identity and granted initial stack.
    pub participant: Participant,
    /// Exact optional inventory.
    pub inventory: Option<Inventory>,
}

/// Public accounting projection, not a second balance authority.
#[derive(Debug, Clone)]
pub struct SeatBalance {
    /// Current spendable stack, excluding pending awards.
    pub stack: ChipAmount,
    /// Current physical inventory.
    pub inventory: Option<Inventory>,
}

/// Room-facing engine operations. Rejections must leave the engine unchanged.
/// Implementations own eligibility, timeout policy and all spendable balances.
pub trait RoomGame: GameEngine {
    /// Card-free current progression; must not construct a recipient/private view.
    fn public_phase(&self) -> crate::protocol::dto::views::Phase;
    /// Adds an undealt reservation without changing existing hand participants.
    /// # Errors
    /// Rejects invalid or occupied seats without mutation.
    fn admit(&mut self, grant: SeatGrant) -> Result<(), EngineError>;
    /// Removes only the next-hand seat and returns its exact current balance.
    /// Allowed before the first hand or after exact outcome commit; retains
    /// completed results, position anchors, configuration and solver ownership.
    /// Empty-roster policy and authorization belong to the caller.
    /// # Errors
    /// Rejects any playing/pending hand (including undealt reservations) with
    /// `HandInProgress`, or an unknown player with `UnknownParticipant`, atomically.
    fn release(&mut self, player: PlayerId) -> Result<SeatBalance, EngineError>;
    /// Prepares the eligible frozen participant set from current engine balances.
    /// # Errors
    /// Rejects invalid eligibility or a current playing/pending hand.
    fn prepare_start(&self, hand: HandId) -> Result<HandStart, EngineError>;
    /// Identifies only a participant currently able to act, never an all-in player.
    fn current_actor(&self) -> Option<PlayerId>;
    /// Chooses a legal timeout action. NLHE checks when legal, otherwise folds.
    fn timeout_action(legal: Self::LegalActions) -> Self::Action;
    /// Projects current public accounting for an admitted principal.
    /// # Errors
    /// Rejects an unknown participant.
    fn balance(&self, player: PlayerId) -> Result<SeatBalance, EngineError>;
}
