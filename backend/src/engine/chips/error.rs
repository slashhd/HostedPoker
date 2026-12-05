//! Typed failures at chip configuration and payment boundaries.

use crate::engine::money::MoneyError;
use thiserror::Error;

/// A rejected chip operation; rejected operations never mutate inventories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ChipError {
    /// Amount arithmetic exceeded its storage domain.
    #[error(transparent)]
    Money(#[from] MoneyError),
    /// Denominations must contain one and be unique, positive, and at most eight.
    #[error("invalid denomination set")]
    Denominations,
    /// Configured or requested value exceeds the room solver budget.
    #[error("circulating value exceeds configured limit")]
    CirculatingLimit,
    /// Buy-in is outside the configured bounds or the safety maximum.
    #[error("invalid buy-in")]
    BuyIn,
    /// Blinds and buy-in bounds violate the ordered settings contract.
    #[error("invalid blind or buy-in bounds")]
    Settings,
    /// Counts do not match the denomination set or exact starting stack.
    #[error("invalid inventory template")]
    Template,
    /// Chip counts overflow their bounded representation.
    #[error("chip count overflow")]
    CountOverflow,
    /// The selected chips are not held by this player.
    #[error("payment selection is not available")]
    Selection,
    /// Selection value or stack is smaller than the incremental debit.
    #[error("insufficient payment value")]
    InsufficientValue,
    /// Numeric-only rooms cannot accept physical payment selections.
    #[error("manual payment is disabled")]
    NumericSelection,
    /// The supplied solver uses another denomination set.
    #[error("solver denominations do not match inventory")]
    SolverMismatch,
    /// Physical bags must share the room denomination profile and value cap.
    #[error("inventory profiles do not match")]
    InventoryMismatch,
    /// A bounded allocation could not be reserved.
    #[error("solver allocation failed")]
    Allocation,
    /// A computed table is internally inconsistent.
    #[error("invalid solver table")]
    SolverInvariant,
}
