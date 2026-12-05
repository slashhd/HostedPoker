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

/// Disposition of the existing action opportunity, not merely its actor identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionOpportunity {
    /// Retain the existing turn (including its absence) byte-for-byte.
    Preserved,
    /// Legal progression requires replacing or clearing the turn.
    Replaced,
}

/// Accounting retention after a hand-only departure; no variant releases a seat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandParticipation {
    /// The member is absent from the current hand's frozen participant set.
    Undealt,
    /// The member remains in the unresolved hand's accounting, even after folding.
    Dealt,
    /// The member belongs to a prepared or committed immutable outcome.
    Frozen,
}

/// Game-neutral departure facts needed by room orchestration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandDeparture {
    /// Whether the existing action opportunity survives exactly.
    pub opportunity: ActionOpportunity,
    /// Whether the member is retained in current hand accounting.
    pub participation: HandParticipation,
}

/// Room-facing engine operations. Rejections must leave the engine unchanged.
/// Implementations own eligibility, timeout policy and all spendable balances.
pub trait RoomGame: GameEngine {
    /// Opts into bounded preparation driven by the owning actor task.
    /// Detached dispatch keeps the engine's synchronous default.
    fn enable_sliced_settlement(&mut self) {}
    /// Whether a terminal hand still needs preparation before it has an outcome.
    fn settlement_planning(&self) -> bool {
        false
    }
    /// Advances one bounded CPU slice; true means a newly prepared pending outcome.
    /// The engine alone retains the cursor and validates its hand ownership.
    /// # Errors
    /// Returns a typed preparation failure without publishing or submitting awards.
    fn advance_settlement(&mut self) -> Result<bool, super::commands::ActorError> {
        Ok(false)
    }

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
    /// Grants an explicit buy-in to an existing zero-stack seat between hands.
    /// Retains identity, seat, availability, frozen hand/results and positions;
    /// changes only that balance and its validated physical inventory.
    /// Authorization and room revision/accounting publication belong to the caller.
    /// # Errors
    /// Rejects unknown principals with `UnknownParticipant`, unresolved hands
    /// (including failed persistence) with `HandInProgress`, and nonzero stacks,
    /// invalid amounts or circulation overflow with `IllegalAction`, atomically.
    fn rebuy(&mut self, player: PlayerId, amount: ChipAmount) -> Result<(), EngineError>;
    /// Surrenders live hand eligibility without releasing ownership or changing
    /// next-hand availability. All-in eligibility and frozen outcomes survive.
    /// # Errors
    /// Rejects unknown participants with `UnknownParticipant`, or failed legal
    /// progression with an engine error, without mutation.
    fn depart_hand(&mut self, player: PlayerId) -> Result<HandDeparture, EngineError>;
    /// Reads explicit next-hand sit-out metadata, independent of positive-stack eligibility.
    /// # Errors
    /// Rejects an unknown participant without mutation.
    fn is_sitting_out(&self, player: PlayerId) -> Result<bool, EngineError>;
    /// Sets next-hand availability only and returns whether that metadata changed.
    /// Sitting in never grants chips or changes an already dealt participant.
    /// # Errors
    /// Rejects an unknown participant atomically.
    fn set_sit_out(&mut self, player: PlayerId, sit_out: bool) -> Result<bool, EngineError>;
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
