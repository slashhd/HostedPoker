//! Byte-packed immutable lobby revisions for all-or-nothing queue admission.
use super::outbound::{CAPACITY, OutboundError, serialize_bounded};
use crate::protocol::{
    dto::{counts::V1, lobby::LobbyPart, views::LobbySnapshot},
    events::ServerMessage,
};
use std::collections::HashSet;

/// Which discovery event this complete set delivers.
#[derive(Debug, Clone, Copy)]
pub enum LobbyEvent {
    /// Explicit fresh subscription snapshot.
    Snapshot,
    /// Fresh revision after public state changes.
    Updated,
}

impl LobbyEvent {
    const fn message(self, part: LobbyPart) -> ServerMessage {
        match self {
            Self::Snapshot => ServerMessage::LobbySnapshot {
                protocol_version: V1,
                part,
            },
            Self::Updated => ServerMessage::LobbyUpdated {
                protocol_version: V1,
                part,
            },
        }
    }
}

/// A complete, checked revision. Its parts cannot be mutated independently.
#[derive(Debug)]
pub struct LobbyBatch {
    messages: Vec<ServerMessage>,
}

impl LobbyBatch {
    /// Packs one complete snapshot without dropping or reordering summaries.
    /// # Errors
    /// Rejects excess/duplicate rooms, oversized summaries and excess queue demand.
    pub fn new(snapshot: &LobbySnapshot, event: LobbyEvent) -> Result<Self, OutboundError> {
        let total_rooms = u32::try_from(snapshot.rooms.len())
            .map_err(|_| OutboundError::InvalidLobby)?
            .try_into()
            .map_err(|_| OutboundError::InvalidLobby)?;
        let mut identities = HashSet::new();
        if snapshot
            .rooms
            .iter()
            .any(|room| !identities.insert(room.room_id.0))
        {
            return Err(OutboundError::InvalidLobby);
        }
        let mut part = LobbyPart {
            revision: snapshot.revision,
            part_index: 127.try_into().map_err(|_| OutboundError::InvalidLobby)?,
            part_count: 128.try_into().map_err(|_| OutboundError::InvalidLobby)?,
            total_rooms,
            rooms: vec![],
        };
        let mut parts = Vec::new();
        for room in &snapshot.rooms {
            part.rooms.push(room.clone());
            match serialize_bounded(&event.message(part.clone())) {
                Ok(_) => {}
                Err(OutboundError::Oversized) => {
                    part.rooms.pop();
                    if part.rooms.is_empty() {
                        return Err(OutboundError::Oversized);
                    }
                    parts.push(part.clone());
                    part.rooms = vec![room.clone()];
                    serialize_bounded(&event.message(part.clone()))?;
                }
                Err(error) => return Err(error),
            }
        }
        parts.push(part);
        if parts.len() > CAPACITY {
            return Err(OutboundError::CriticalOverflow);
        }
        let part_count = u32::try_from(parts.len())
            .map_err(|_| OutboundError::InvalidLobby)?
            .try_into()
            .map_err(|_| OutboundError::InvalidLobby)?;
        let messages = parts
            .into_iter()
            .enumerate()
            .map(|(index, mut part)| {
                part.part_index = u32::try_from(index)
                    .map_err(|_| OutboundError::InvalidLobby)?
                    .try_into()
                    .map_err(|_| OutboundError::InvalidLobby)?;
                part.part_count = part_count;
                Ok(event.message(part))
            })
            .collect::<Result<_, OutboundError>>()?;
        Ok(Self { messages })
    }

    /// Complete ordered event set, safe for serialization or atomic admission.
    #[must_use]
    pub fn messages(&self) -> &[ServerMessage] {
        &self.messages
    }
}
