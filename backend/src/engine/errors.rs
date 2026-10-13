//! Typed, transport-independent failures at the game boundary.

use super::{
    ids::{PlayerId, UserId},
    money::MoneyError,
};
use thiserror::Error;

/// Rejected operations must leave authoritative state unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum EngineError {
    /// A hand must freeze at least one participant; game-specific minima may be higher.
    #[error("participant snapshot is empty")]
    EmptyParticipants,
    /// A principal cannot occupy two entries.
    #[error("duplicate player {0}")]
    DuplicatePlayer(PlayerId),
    /// A registered account cannot contribute two results.
    #[error("duplicate user {0}")]
    DuplicateUser(UserId),
    /// The principal was not dealt into this hand.
    #[error("unknown participant {0}")]
    UnknownParticipant(PlayerId),
    /// Resolution must include exactly the original participants and starting values.
    #[error("participant snapshot mismatch")]
    ParticipantSnapshotMismatch,
    /// Starting a hand cannot discard playing or pending state.
    #[error("hand is already in progress")]
    HandInProgress,
    /// Wagers and resolution are accepted only while playing.
    #[error("hand is not playing")]
    HandNotPlaying,
    /// Only a resolved, uncommitted outcome may be committed.
    #[error("outcome is not pending")]
    OutcomeNotPending,
    /// Both hand and canonical payload hash must match the pending result.
    #[error("outcome identity mismatch")]
    OutcomeIdentityMismatch,
    /// The supplied identifier has already been used by the last hand.
    #[error("hand identifier reused")]
    HandIdReused,
    /// A game-specific action is not legal in the current state.
    #[error("illegal action")]
    IllegalAction,
    /// Inclusive lower and upper amount bounds were reversed.
    #[error("invalid amount bounds")]
    InvalidBounds,
    /// End stacks must conserve starting value.
    #[error("settlement does not conserve value")]
    ValueNotConserved,
    /// Credits fit the end stack; only awards may increase the starting stack.
    #[error("settlement credits do not reconcile with participant stacks")]
    InvalidCredits,
    /// Checked money arithmetic failed.
    #[error(transparent)]
    Money(#[from] MoneyError),
}
