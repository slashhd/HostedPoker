//! Version-one client messages. Public IDs never select the acting principal.

pub mod access;
pub mod counts;
pub mod lobby;
pub mod rest;
pub mod scalars;
pub mod settings;
pub mod views;

use counts::ProtocolVersion;
use scalars::{ChipAmount, CommandId, HandId, IncarnationId, Revision, RoomId, TurnId};
use settings::{ChipSelection, RoomSettings};

use super::errors::ProtocolError;

wire_enum!(PlayerAction, "Wager intent only; toAmount is the total street commitment, never the debit.", {
    Fold {},
    Check {},
    Call { payment_selection: Option<Vec<ChipSelection>> },
    Bet { to_amount: ChipAmount, payment_selection: Option<Vec<ChipSelection>> },
    Raise { to_amount: ChipAmount, payment_selection: Option<Vec<ChipSelection>> },
    AllIn { payment_selection: Option<Vec<ChipSelection>> },
});

wire_enum!(ClientMessage, "Strict v1 commands; session authorization supplies identity outside this type.", {
    Hello { protocol_version: ProtocolVersion, command_id: CommandId, csrf_token: String },
    SubscribeLobby { protocol_version: ProtocolVersion, command_id: CommandId },
    SubscribeRoom { protocol_version: ProtocolVersion, command_id: CommandId, room_id: RoomId, incarnation_id: IncarnationId },
    RequestSnapshot { protocol_version: ProtocolVersion, command_id: CommandId, room_id: RoomId, incarnation_id: IncarnationId },
    PlayerAction { protocol_version: ProtocolVersion, command_id: CommandId, room_id: RoomId, incarnation_id: IncarnationId, revision: Revision, hand_id: HandId, turn_id: TurnId, action: PlayerAction },
    SetSitOut { protocol_version: ProtocolVersion, command_id: CommandId, room_id: RoomId, incarnation_id: IncarnationId, sit_out: bool },
    LeaveRoom { protocol_version: ProtocolVersion, command_id: CommandId, room_id: RoomId, incarnation_id: IncarnationId },
    Rebuy { protocol_version: ProtocolVersion, command_id: CommandId, room_id: RoomId, incarnation_id: IncarnationId, amount: ChipAmount },
    Start { protocol_version: ProtocolVersion, command_id: CommandId, room_id: RoomId, incarnation_id: IncarnationId },
    SkipResult { protocol_version: ProtocolVersion, command_id: CommandId, room_id: RoomId, incarnation_id: IncarnationId, hand_id: HandId },
    Pause { protocol_version: ProtocolVersion, command_id: CommandId, room_id: RoomId, incarnation_id: IncarnationId },
    Resume { protocol_version: ProtocolVersion, command_id: CommandId, room_id: RoomId, incarnation_id: IncarnationId },
    Close { protocol_version: ProtocolVersion, command_id: CommandId, room_id: RoomId, incarnation_id: IncarnationId },
    UpdateSettings { protocol_version: ProtocolVersion, command_id: CommandId, room_id: RoomId, incarnation_id: IncarnationId, settings: RoomSettings, #[serde(default, skip_serializing_if = "Option::is_none")] #[ts(optional)] access: Option<access::RoomAccessUpdate> },
});

/// Parses an untrusted JSON frame, with major-version rejection before dispatch.
/// # Errors
/// Returns a sanitized mismatch or invalid-message error; no input is echoed.
pub fn parse_client_message(input: &str) -> Result<ClientMessage, ProtocolError> {
    parse_message(input)
}

fn parse_message<T: serde::de::DeserializeOwned>(input: &str) -> Result<T, ProtocolError> {
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct VersionProbe {
        protocol_version: u32,
    }
    let probe: VersionProbe =
        serde_json::from_str(input).map_err(|_| ProtocolError::InvalidMessage {})?;
    if probe.protocol_version != 1 {
        return Err(ProtocolError::ProtocolMismatch {
            supported_version: 1,
        });
    }
    serde_json::from_str(input).map_err(|_| ProtocolError::InvalidMessage {})
}
