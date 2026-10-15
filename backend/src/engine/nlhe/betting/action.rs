//! Betting input and rejection vocabulary, independent of transport authority.

use crate::engine::{
    chips::{ChangeTable, ChipError},
    errors::EngineError,
    money::{ChipAmount, MoneyError},
    nlhe::deck::DeckError,
    nlhe::settlement::SettlementError,
};

/// Explicit player intent; amounts are total commitments on the current street.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Surrender eligibility without removing prior contributions.
    Fold,
    /// Take free action when no additional call is owed.
    Check,
    /// Pay the outstanding call, or the entire stack when shorter.
    Call,
    /// Open an unbet street to this total, including a short all-in.
    BetTo(ChipAmount),
    /// Raise an existing wager to this total, including a short all-in.
    RaiseTo(ChipAmount),
    /// Commit the entire remaining stack, subject to ordinary raise rights.
    AllIn,
}

/// Action plus optional physical payment and a trusted prebuilt solver.
/// The sender is supplied separately by the authorized room, never by this value.
#[derive(Debug, Clone, Copy)]
pub struct ActionRequest<'a> {
    pub(super) action: Action,
    pub(super) selection: Option<&'a [u32]>,
    pub(super) solver: Option<&'a ChangeTable>,
    pub(super) settlement_solvers: &'a [&'a ChangeTable],
}

impl<'a> ActionRequest<'a> {
    /// Numeric/automatic intent. No client-defined debit or principal is accepted.
    #[must_use]
    pub const fn new(action: Action) -> Self {
        Self {
            action,
            selection: None,
            solver: None,
            settlement_solvers: &[],
        }
    }

    /// Selects owned chips in the current inventory's ascending denomination order.
    #[must_use]
    pub const fn with_selection(mut self, counts: &'a [u32]) -> Self {
        self.selection = Some(counts);
        self
    }

    /// Supplies a matching change table prepared outside the engine/runtime.
    #[must_use]
    pub const fn with_solver(mut self, solver: &'a ChangeTable) -> Self {
        self.solver = Some(solver);
        self
    }

    /// Supplies all dealt inventory keys for a possible legal terminal.
    /// The payment solver is also available for homogeneous inventories.
    #[must_use]
    pub const fn with_settlement_solvers(self, solvers: &'a [&'a ChangeTable]) -> Self {
        Self {
            settlement_solvers: solvers,
            ..self
        }
    }
}

/// Typed rejection; every rejected action preserves the authoritative hand.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BettingError {
    /// There is no started hand.
    #[error("no active hand")]
    NoHand,
    /// Betting ended; settlement owns further progression.
    #[error("betting is complete")]
    BettingComplete,
    /// The separately supplied principal was not dealt into this hand.
    #[error("unknown dealt player")]
    UnknownPlayer,
    /// Only the current active seat may act.
    #[error("action is out of turn")]
    OutOfTurn,
    /// A check cannot pay an outstanding wager.
    #[error("check faces a wager")]
    CheckFacingWager,
    /// Call is not a synonym for check in the typed action contract.
    #[error("there is no wager to call")]
    CallWithoutWager,
    /// Opening bets cannot replace raises.
    #[error("bet faces an existing wager")]
    BetFacingWager,
    /// Raises cannot replace opening bets.
    #[error("there is no wager to raise")]
    RaiseWithoutWager,
    /// Target is not a full wager/raise or the player's exact short all-in.
    #[error("target is below the minimum")]
    BelowMinimum,
    /// Target exceeds this player's current street commitment plus remaining stack.
    #[error("insufficient stack")]
    InsufficientStack,
    /// The player has not faced a full increment since their last voluntary action.
    #[error("raising has not reopened")]
    RaiseClosed,
    /// No other non-folded player has chips to contest a further wager.
    #[error("cannot bet into a dry side pot")]
    DrySidePot,
    /// Fold/check cannot be used as an inventory exchange.
    #[error("payment selection requires a debit")]
    UnexpectedPayment,
    /// A physical debit requires a prebuilt matching solver.
    #[error("missing prepared inventory solver")]
    MissingSolver,
    /// Physical payment failed validation.
    #[error(transparent)]
    Chips(#[from] ChipError),
    /// Exact arithmetic failed.
    #[error(transparent)]
    Money(#[from] MoneyError),
    /// A consuming deal failed before publication.
    #[error(transparent)]
    Deck(#[from] DeckError),
    /// A checked generic amount bound failed.
    #[error(transparent)]
    Bounds(#[from] EngineError),
    /// Final bank preparation failed; the entire triggering action is rejected.
    #[error(transparent)]
    Settlement(#[from] SettlementError),
}
