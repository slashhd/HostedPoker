//! Immutable hand-start facts, independent of current room membership.

use super::{
    errors::EngineError,
    ids::{HandId, PlayerId, UserId},
    money::ChipAmount,
};
use std::collections::BTreeSet;

/// A session-authorized principal, optional registered account and starting stack.
/// The room supplies this mapping; public player IDs are not authentication.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Participant {
    player_id: PlayerId,
    user_id: Option<UserId>,
    starting_stack: ChipAmount,
}

impl Participant {
    /// Freezes facts already authorized by the owning room.
    #[must_use]
    pub const fn new(
        player_id: PlayerId,
        user_id: Option<UserId>,
        starting_stack: ChipAmount,
    ) -> Self {
        Self {
            player_id,
            user_id,
            starting_stack,
        }
    }
    /// Stable registered or ephemeral guest principal.
    #[must_use]
    pub const fn player_id(self) -> PlayerId {
        self.player_id
    }
    /// Account to receive durable statistics, or none for a guest.
    #[must_use]
    pub const fn user_id(self) -> Option<UserId> {
        self.user_id
    }
    /// Stack before any hand contribution.
    #[must_use]
    pub const fn starting_stack(self) -> ChipAmount {
        self.starting_stack
    }
}

/// Owned snapshot that cannot change when a player leaves or disconnects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandStart {
    hand_id: HandId,
    participants: Vec<Participant>,
}

impl HandStart {
    /// Takes ownership and sorts by player UUID for canonical settlement ordering.
    /// The caller must supply a globally fresh hand ID. Seat order belongs to the game,
    /// not this identity-sorted accounting snapshot.
    /// # Errors
    /// Rejects empty snapshots, duplicate players and duplicate registered users.
    pub fn new(hand_id: HandId, participants: Vec<Participant>) -> Result<Self, EngineError> {
        if participants.is_empty() {
            return Err(EngineError::EmptyParticipants);
        }
        let mut snapshot = Self {
            hand_id,
            participants,
        };
        snapshot
            .participants
            .sort_unstable_by_key(|participant| participant.player_id);
        let mut players = BTreeSet::new();
        let mut users = BTreeSet::new();
        for participant in &snapshot.participants {
            if !players.insert(participant.player_id) {
                return Err(EngineError::DuplicatePlayer(participant.player_id));
            }
            if let Some(user_id) = participant.user_id
                && !users.insert(user_id)
            {
                return Err(EngineError::DuplicateUser(user_id));
            }
        }
        Ok(snapshot)
    }
    /// Unique hand identity assigned before dealing.
    #[must_use]
    pub const fn hand_id(&self) -> HandId {
        self.hand_id
    }
    /// All dealt participants, including later folders or leavers.
    #[must_use]
    pub fn participants(&self) -> &[Participant] {
        &self.participants
    }
    /// Looks up an original participant without consulting live membership.
    /// # Errors
    /// Returns [`EngineError::UnknownParticipant`] for an undealt principal.
    pub fn participant(&self, player_id: PlayerId) -> Result<&Participant, EngineError> {
        self.participants
            .iter()
            .find(|participant| participant.player_id == player_id)
            .ok_or(EngineError::UnknownParticipant(player_id))
    }
}
