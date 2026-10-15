//! Immutable, card-free completion data. No authoritative state is serializable.

pub use super::settlement::Settlement;
use super::{
    errors::EngineError,
    ids::HandId,
    money::{ChipAmount, MoneyError},
    participants::HandStart,
};

/// Digest of the exact versioned canonical payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PayloadHash([u8; 32]);

impl PayloadHash {
    /// SHA-256 of the exact canonical v1 accounting bytes, shared with storage.
    #[must_use]
    pub fn sha256(payload: &[u8]) -> Self {
        use sha2::{Digest, Sha256};
        Self(Sha256::digest(payload).into())
    }

    /// Wraps a digest produced by the configured cryptographic hash function.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Bytes for storage and receipt comparison.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

/// Exact hand and payload identity required by a storage-success receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OutcomeIdentity {
    hand_id: HandId,
    payload_hash: PayloadHash,
}

impl OutcomeIdentity {
    /// Reconstructs a receipt identity; construction is not storage approval.
    #[must_use]
    pub const fn new(hand_id: HandId, payload_hash: PayloadHash) -> Self {
        Self {
            hand_id,
            payload_hash,
        }
    }

    /// Globally unique hand identity.
    #[must_use]
    pub const fn hand_id(self) -> HandId {
        self.hand_id
    }

    /// Hash frozen at resolution.
    #[must_use]
    pub const fn payload_hash(self) -> PayloadHash {
        self.payload_hash
    }
}

/// Frozen settlement, retained unchanged across asynchronous persistence retries.
/// Only accounting facts belong here: never cards, decks, seeds or game state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingOutcome {
    start: HandStart,
    results: Vec<Settlement>,
    canonical_payload: Vec<u8>,
    identity: OutcomeIdentity,
}

impl PendingOutcome {
    /// Validates and freezes all results, then hashes their exact canonical bytes.
    /// The trusted composition root supplies one deterministic cryptographic hash
    /// algorithm for all producers and storage consumers, never client input.
    /// Production NLHE and storage use [`PayloadHash::sha256`].
    ///
    /// Encoding v1: domain prefix, hand UUID, u64 participant count, then sorted
    /// records of player UUID, optional-user tag/UUID, start/end/award/refund u64
    /// values and a showdown byte. Integers are big-endian; booleans are 0 or 1.
    /// Win flags are derived from award and showdown, not independent inputs.
    /// # Errors
    /// Rejects missing/foreign/duplicate results, excess credits, gains without
    /// awards, unbalanced totals and overflow. Hashing follows validation.
    pub fn new(
        start: HandStart,
        results: Vec<Settlement>,
        hash: &impl Fn(&[u8]) -> PayloadHash,
    ) -> Result<Self, EngineError> {
        let mut sorted = results;
        sorted.sort_unstable_by_key(|result| result.player_id());
        if sorted.len() != start.participants().len() {
            return Err(EngineError::ParticipantSnapshotMismatch);
        }
        let mut starting_total = ChipAmount::ZERO;
        let mut ending_total = ChipAmount::ZERO;
        for (participant, result) in start.participants().iter().zip(&sorted) {
            if participant.player_id() != result.player_id() {
                return Err(EngineError::ParticipantSnapshotMismatch);
            }
            if result.award().checked_add(result.refund())? > result.end_stack() {
                return Err(EngineError::InvalidCredits);
            }
            if result.end_stack().checked_sub(result.award())? > participant.starting_stack() {
                return Err(EngineError::InvalidCredits);
            }
            starting_total = starting_total.checked_add(participant.starting_stack())?;
            ending_total = ending_total.checked_add(result.end_stack())?;
        }
        if starting_total != ending_total {
            return Err(EngineError::ValueNotConserved);
        }
        let count = u64::try_from(sorted.len()).map_err(|_| MoneyError::OutOfRange)?;
        let mut bytes = b"openholdem.outcome.v1\0".to_vec();
        bytes.extend_from_slice(start.hand_id().as_uuid().as_bytes());
        bytes.extend_from_slice(&count.to_be_bytes());
        for (participant, result) in start.participants().iter().zip(&sorted) {
            bytes.extend_from_slice(participant.player_id().as_uuid().as_bytes());
            match participant.user_id() {
                Some(user_id) => {
                    bytes.push(1);
                    bytes.extend_from_slice(user_id.as_uuid().as_bytes());
                }
                None => bytes.push(0),
            }
            for amount in [
                participant.starting_stack(),
                result.end_stack(),
                result.award(),
                result.refund(),
            ] {
                bytes.extend_from_slice(&amount.value().to_be_bytes());
            }
            bytes.push(u8::from(result.showdown_played()));
        }
        let identity = OutcomeIdentity::new(start.hand_id(), hash(&bytes));
        Ok(Self {
            start,
            results: sorted,
            canonical_payload: bytes,
            identity,
        })
    }

    /// Exact immutable identity expected at commit.
    #[must_use]
    pub const fn identity(&self) -> OutcomeIdentity {
        self.identity
    }

    /// Frozen hand-start principal mapping and stacks, even for departed players.
    #[must_use]
    pub const fn start(&self) -> &HandStart {
        &self.start
    }

    /// One result per dealt participant, in canonical player order.
    #[must_use]
    pub fn results(&self) -> &[Settlement] {
        &self.results
    }

    /// Versioned bytes hashed at construction, excluding all private game data.
    #[must_use]
    pub fn canonical_payload(&self) -> &[u8] {
        &self.canonical_payload
    }
}

/// Common accounting boundary for game-specific immutable prepared outcomes.
///
/// Implementations must keep settlement stable for the outcome's entire lifetime;
/// extra game-specific prepared data is internal and must never contain cards.
pub trait GameOutcome: Send + Sync {
    /// Borrow the frozen settlement, never reconstructed from current membership.
    fn settlement(&self) -> &PendingOutcome;
}

impl GameOutcome for PendingOutcome {
    fn settlement(&self) -> &PendingOutcome {
        self
    }
}
