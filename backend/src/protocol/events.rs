//! Versioned server events with safe projections and non-coalescible outcomes.

use super::{
    dto::{
        counts::ProtocolVersion,
        scalars::{CommandId, IncarnationId, PlayerId, Revision, RoomId, UnixMillis},
        views::{LobbySnapshot, RoomSnapshot},
    },
    errors::ProtocolError,
};

wire_enum!(CommandStatus, "A rejection always has a typed error; acceptance never does.", {
    Accepted {}, Rejected { error: ProtocolError },
});

/// Room-update routing discriminator; only `state_changed` is coalescible.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    ts_rs::TS,
)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    /// Ordinary fresh projection, replaceable by a newer ordinary snapshot.
    StateChanged,
    /// Durable completion, retained in FIFO order.
    HandCompleted,
    /// Next hand began, retained in FIFO order.
    HandStarted,
}

wire_enum!(ServerMessage, "Version-one server events; room payloads contain recipient projections only.", {
    Welcome { protocol_version: ProtocolVersion, player_id: PlayerId, server_time: UnixMillis },
    LobbySnapshot { protocol_version: ProtocolVersion, snapshot: LobbySnapshot },
    LobbyUpdated { protocol_version: ProtocolVersion, snapshot: LobbySnapshot },
    RoomSnapshot { protocol_version: ProtocolVersion, snapshot: RoomSnapshot },
    RoomUpdated { protocol_version: ProtocolVersion, change_kind: ChangeKind, snapshot: RoomSnapshot },
    CommandResult { protocol_version: ProtocolVersion, command_id: CommandId, revision: Revision, status: CommandStatus },
    RoomClosed { protocol_version: ProtocolVersion, room_id: RoomId, incarnation_id: IncarnationId, revision: Revision },
    Error { protocol_version: ProtocolVersion, error: ProtocolError },
});
