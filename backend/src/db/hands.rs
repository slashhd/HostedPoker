//! Frozen, card-free inputs to the completed-hand writer.

use super::{chips_to_integer, persistence::WriteError};
use crate::engine::{
    ids::{RoomId, UserId},
    money::NetDelta,
    outcome::{OutcomeIdentity, PayloadHash, PendingOutcome},
};

/// A room lifetime, distinct from its public room ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IncarnationId(pub uuid::Uuid);

/// Nonnegative Unix seconds captured once when settlement is prepared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompletedAt(i64);

impl CompletedAt {
    /// Parses the persistent timestamp boundary.
    /// # Errors
    /// Rejects negative Unix timestamps.
    pub const fn new(seconds: i64) -> Result<Self, WriteError> {
        if seconds < 0 {
            Err(WriteError::InvalidTimestamp)
        } else {
            Ok(Self(seconds))
        }
    }

    /// Exact Unix seconds.
    #[must_use]
    pub const fn seconds(self) -> i64 {
        self.0
    }
}

/// Server-owned metadata frozen with the accounting, never rebuilt on retry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompletionMetadata {
    /// Public room identity.
    pub room_id: RoomId,
    /// Exact room lifetime.
    pub incarnation_id: IncarnationId,
    /// Time of completion, not time of the persistence attempt.
    pub completed_at: CompletedAt,
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub(crate) struct RegisteredResult {
    pub user_id: String,
    pub start_stack: i64,
    pub end_stack: i64,
    pub net_delta: i64,
    pub unmatched_refund: i64,
    pub awards: i64,
    pub won: bool,
    pub showdown_played: bool,
    pub showdown_won: bool,
}

/// Complete immutable write input. Guest identities and canonical bytes are not retained.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrozenHand {
    identity: OutcomeIdentity,
    metadata: CompletionMetadata,
    pub(crate) results: Vec<(UserId, RegisteredResult)>,
}

impl FrozenHand {
    /// Freezes validated engine accounting and checks the shared canonical SHA-256.
    /// # Errors
    /// Rejects a noncanonical digest or an unrepresentable persistent quantity.
    pub fn new(metadata: CompletionMetadata, outcome: &PendingOutcome) -> Result<Self, WriteError> {
        if PayloadHash::sha256(outcome.canonical_payload()) != outcome.identity().payload_hash() {
            return Err(WriteError::HashMismatch);
        }
        let mut results = Vec::new();
        for (participant, result) in outcome.start().participants().iter().zip(outcome.results()) {
            if let Some(user_id) = participant.user_id() {
                results.push((
                    user_id,
                    RegisteredResult {
                        user_id: user_id.to_string(),
                        start_stack: chips_to_integer(participant.starting_stack())?,
                        end_stack: chips_to_integer(result.end_stack())?,
                        net_delta: NetDelta::between(
                            participant.starting_stack(),
                            result.end_stack(),
                        )?
                        .value(),
                        unmatched_refund: chips_to_integer(result.refund())?,
                        awards: chips_to_integer(result.award())?,
                        won: result.won(),
                        showdown_played: result.showdown_played(),
                        showdown_won: result.showdown_won(),
                    },
                ));
            }
        }
        results.sort_unstable_by_key(|(user_id, _)| *user_id);
        Ok(Self {
            identity: outcome.identity(),
            metadata,
            results,
        })
    }

    /// Identity usable by the engine only after a successful durable receipt.
    #[must_use]
    pub const fn identity(&self) -> OutcomeIdentity {
        self.identity
    }

    /// Original metadata, including the original completion timestamp.
    #[must_use]
    pub const fn metadata(&self) -> CompletionMetadata {
        self.metadata
    }
}
