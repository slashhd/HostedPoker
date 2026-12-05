//! REST transport vocabulary only; no authentication or route implementation.

use super::{
    counts::ProtocolVersion,
    scalars::{ChipAmount, CommandId, Counter, IncarnationId, PlayerId, RoomId, UserId},
    settings::RoomSettings,
    views::LobbySnapshot,
};
use crate::protocol::errors::ProtocolError;

/// Parses a REST mutation with the same sanitized version rejection as WebSocket commands.
/// # Errors
/// Returns a protocol mismatch or invalid-message error without echoing credentials.
pub fn parse_rest_request(input: &str) -> Result<RestRequest, ProtocolError> {
    super::parse_message(input)
}

wire_enum!(RestRequest, "Versioned JSON mutation bodies; endpoint adapters enforce the matching variant.", {
    Register { protocol_version: ProtocolVersion, username: String, display_name: String, password: String },
    Login { protocol_version: ProtocolVersion, username: String, password: String },
    Guest { protocol_version: ProtocolVersion }, Logout { protocol_version: ProtocolVersion },
    CreateRoom { protocol_version: ProtocolVersion, command_id: CommandId, settings: RoomSettings, password: Option<String>, #[serde(default, skip_serializing_if = "Option::is_none")] #[ts(optional)] hidden: Option<bool> },
    JoinRoom { protocol_version: ProtocolVersion, command_id: CommandId, room_id: RoomId, password: Option<String>, buy_in: ChipAmount },
    JoinByCode { protocol_version: ProtocolVersion, command_id: CommandId, code: String, password: Option<String>, buy_in: Option<ChipAmount> },
});
wire_enum!(SessionIdentity, "Public session identity, never a credential or client authorization claim.", {
    Bootstrap {}, Guest { player_id: PlayerId, display_name: String },
    Registered { player_id: PlayerId, user_id: UserId, display_name: String },
});
wire_struct!(LifetimeStats, "Exact committed-hand aggregates; ratios are derived by consumers.", {
    hands_played: Counter, hands_won: Counter, showdowns_played: Counter,
    showdowns_won: Counter, chips_won: Counter, chips_lost: Counter,
    biggest_win: Counter, biggest_loss: Counter,
});
wire_enum!(RestResponse, "Versioned safe REST responses; account stats contain no hand secrets.", {
    Session { protocol_version: ProtocolVersion, identity: SessionIdentity, csrf_token: String },
    Stats { protocol_version: ProtocolVersion, stats: LifetimeStats },
    Rooms { protocol_version: ProtocolVersion, snapshot: LobbySnapshot },
    JoinedRoom { protocol_version: ProtocolVersion, room_id: RoomId, incarnation_id: IncarnationId },
    LoggedOut { protocol_version: ProtocolVersion },
    Error { protocol_version: ProtocolVersion, error: ProtocolError },
});
