//! Bounded recipient-safe outbound messages for a connection-owned writer.

use std::{collections::VecDeque, io};

use crate::protocol::{
    dto::scalars::{IncarnationId, Revision, RoomId},
    events::{ChangeKind, ServerMessage},
};

/// Maximum pending events per connection.
pub const CAPACITY: usize = 32;
/// Maximum serialized UTF-8 bytes in one message.
pub const MAX_MESSAGE_BYTES: usize = 65_536;

/// Successful admission of a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnqueueOutcome {
    /// Appended without replacement.
    Enqueued,
    /// Replaced a pending ordinary snapshot at the tail.
    Coalesced,
    /// Kept the equal or newer pending ordinary snapshot.
    Stale,
}

/// Admission failures never change pending messages.
#[derive(Debug, thiserror::Error)]
pub enum OutboundError {
    /// Connection must close rather than lose a critical event.
    #[error("critical outbound queue full; close connection")]
    CriticalOverflow,
    /// No replaceable slot for this ordinary snapshot.
    #[error("ordinary outbound queue full")]
    OrdinaryOverflow,
    /// Serialized message exceeds the transport limit.
    #[error("outbound message exceeds 65536 bytes")]
    Oversized,
    /// A safe DTO could not be serialized.
    #[error("outbound serialization failed")]
    Serialization(#[from] serde_json::Error),
    /// Admission has stopped.
    #[error("outbound queue closed")]
    Closed,
    /// A lobby set violates the complete bounded revision contract.
    #[error("invalid lobby revision")]
    InvalidLobby,
}

/// Synchronous queue owned exclusively by the connection dispatcher.
///
/// The dispatcher serializes producers in authoritative publication order per
/// room/incarnation, including critical events. Stale detection covers pending
/// ordinary snapshots only; there is no replay/history cache after draining.
/// Only pre-authorized recipient projections may enter this queue.
///
/// No operation waits for a socket, lock, channel, or task. On critical overflow
/// the caller must close the slow connection. Other failures require the caller
/// to close or explicitly recover, never spill into another unbounded buffer.
/// `close` stops admission and permits draining; dropping the queue aborts and
/// releases pending data. Socket cancellation and wakeups belong to the owner.
#[derive(Debug, Default)]
pub struct OutboundQueue {
    pending: VecDeque<Pending>,
    closed: bool,
}

impl OutboundQueue {
    /// Atomically admits a complete lobby revision behind existing FIFO events.
    /// # Errors
    /// Serialization, size, capacity or closed errors leave the queue unchanged.
    pub fn try_push_lobby(
        &mut self,
        batch: &super::lobby_parts::LobbyBatch,
    ) -> Result<(), OutboundError> {
        if self.closed {
            return Err(OutboundError::Closed);
        }
        let texts = batch
            .messages()
            .iter()
            .map(serialize_bounded)
            .collect::<Result<Vec<_>, _>>()?;
        if texts.len() > CAPACITY - self.pending.len() {
            return Err(OutboundError::CriticalOverflow);
        }
        self.pending.extend(texts.into_iter().map(|text| Pending {
            text,
            ordinary: None,
        }));
        Ok(())
    }

    /// Serializes and admits a recipient-safe event without waiting.
    /// # Errors
    /// Returns [`OutboundError`] without altering pending messages on failure.
    pub fn try_push(&mut self, message: &ServerMessage) -> Result<EnqueueOutcome, OutboundError> {
        if self.closed {
            return Err(OutboundError::Closed);
        }
        let text = serialize_bounded(message)?;
        let ordinary = ordinary(message);
        let replacement = ordinary.and_then(|incoming| {
            self.pending
                .iter()
                .enumerate()
                .find_map(|(index, pending)| {
                    pending
                        .ordinary
                        .filter(|held| {
                            held.room_id == incoming.room_id
                                && held.incarnation_id == incoming.incarnation_id
                        })
                        .map(|held| (index, incoming.revision.0 <= held.revision.0))
                })
        });
        let outcome = match replacement {
            Some((_, true)) => {
                return Ok(EnqueueOutcome::Stale);
            }
            Some((index, false)) => {
                self.pending.remove(index);
                EnqueueOutcome::Coalesced
            }
            None => {
                if self.pending.len() == CAPACITY {
                    return Err(match ordinary {
                        Some(_) => OutboundError::OrdinaryOverflow,
                        None => OutboundError::CriticalOverflow,
                    });
                }
                EnqueueOutcome::Enqueued
            }
        };
        self.pending.push_back(Pending { text, ordinary });
        Ok(outcome)
    }

    /// Removes the next serialized message for the socket writer.
    pub fn pop_front(&mut self) -> Option<String> {
        self.pending.pop_front().map(|pending| pending.text)
    }

    /// Prevents a new membership generation from coalescing away old queued frames.
    pub(super) fn seal_pending(&mut self) {
        for pending in &mut self.pending {
            pending.ordinary = None;
        }
    }

    /// Stops admission while retaining pending messages for draining.
    pub const fn close(&mut self) {
        self.closed = true;
    }
}

#[derive(Debug)]
struct Pending {
    text: String,
    ordinary: Option<Ordinary>,
}

#[derive(Debug, Clone, Copy)]
struct Ordinary {
    room_id: RoomId,
    incarnation_id: IncarnationId,
    revision: Revision,
}

const fn ordinary(message: &ServerMessage) -> Option<Ordinary> {
    match message {
        ServerMessage::RoomUpdated {
            change_kind,
            snapshot,
            ..
        } => match change_kind {
            ChangeKind::StateChanged => Some(Ordinary {
                room_id: snapshot.room_id,
                incarnation_id: snapshot.incarnation_id,
                revision: snapshot.revision,
            }),
            ChangeKind::HandCompleted | ChangeKind::HandStarted => None,
        },
        ServerMessage::Welcome { .. }
        | ServerMessage::LobbySnapshot { .. }
        | ServerMessage::LobbyUpdated { .. }
        | ServerMessage::RoomSnapshot { .. }
        | ServerMessage::CommandResult { .. }
        | ServerMessage::RoomClosed { .. }
        | ServerMessage::Error { .. } => None,
    }
}

pub(super) fn serialize_bounded(message: &ServerMessage) -> Result<String, OutboundError> {
    let mut size = SerializedSize::default();
    match serde_json::to_writer(&mut size, message) {
        Ok(()) => Ok(serde_json::to_string(message)?),
        Err(_) if size.oversized => Err(OutboundError::Oversized),
        Err(error) => Err(OutboundError::Serialization(error)),
    }
}

#[derive(Default)]
struct SerializedSize {
    bytes: usize,
    oversized: bool,
}

impl io::Write for SerializedSize {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.bytes = self.bytes.saturating_add(bytes.len());
        if self.bytes > MAX_MESSAGE_BYTES {
            self.oversized = true;
            return Err(io::Error::other("outbound message limit"));
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "outbound_tests.rs"]
mod tests;
