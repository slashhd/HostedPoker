use super::{
    ClientMessage, Operation, ProtocolError, RoomIdentity, action_command, identity, scalars,
};
use crate::ws::runtime::settings_lookup::WireSettingsIntent;

pub(super) enum Route {
    Room(
        (
            scalars::CommandId,
            scalars::RoomId,
            scalars::IncarnationId,
            Operation<crate::protocol::dto::PlayerAction>,
        ),
    ),
    Lobby(scalars::CommandId),
    Settings(WireSettingsIntent),
    Leave((scalars::CommandId, RoomIdentity)),
}

pub(super) fn route(message: ClientMessage) -> Result<Route, ProtocolError> {
    Ok(match message {
        ClientMessage::SubscribeRoom {
            command_id,
            room_id,
            incarnation_id,
            ..
        } => Route::Room((command_id, room_id, incarnation_id, Operation::Subscribe)),
        ClientMessage::RequestSnapshot {
            command_id,
            room_id,
            incarnation_id,
            ..
        } => Route::Room((command_id, room_id, incarnation_id, Operation::Snapshot)),
        ClientMessage::Start {
            command_id,
            room_id,
            incarnation_id,
            ..
        } => Route::Room((command_id, room_id, incarnation_id, Operation::Start)),
        ClientMessage::SkipResult {
            command_id,
            room_id,
            incarnation_id,
            hand_id,
            ..
        } => Route::Room((
            command_id,
            room_id,
            incarnation_id,
            Operation::SkipResult(hand_id.0),
        )),
        ClientMessage::Pause {
            command_id,
            room_id,
            incarnation_id,
            ..
        } => Route::Room((command_id, room_id, incarnation_id, Operation::Pause)),
        ClientMessage::Resume {
            command_id,
            room_id,
            incarnation_id,
            ..
        } => Route::Room((command_id, room_id, incarnation_id, Operation::Resume)),
        ClientMessage::Close {
            command_id,
            room_id,
            incarnation_id,
            ..
        } => Route::Room((command_id, room_id, incarnation_id, Operation::Close)),
        ClientMessage::PlayerAction {
            command_id,
            room_id,
            incarnation_id,
            revision,
            hand_id,
            turn_id,
            action,
            ..
        } => Route::Room(action_command(
            command_id,
            (room_id, incarnation_id),
            (revision, hand_id, turn_id, action),
        )),
        ClientMessage::Hello { .. } => return Err(ProtocolError::InvalidMessage {}),
        ClientMessage::SubscribeLobby { command_id, .. } => Route::Lobby(command_id),
        ClientMessage::UpdateSettings {
            command_id,
            room_id,
            incarnation_id,
            settings,
            access,
            ..
        } => Route::Settings(WireSettingsIntent {
            command: command_id,
            room: identity(room_id, incarnation_id),
            settings,
            access,
        }),
        ClientMessage::SetSitOut {
            command_id,
            room_id,
            incarnation_id,
            sit_out,
            ..
        } => Route::Room((
            command_id,
            room_id,
            incarnation_id,
            Operation::SetSitOut(sit_out),
        )),
        ClientMessage::LeaveRoom {
            command_id,
            room_id,
            incarnation_id,
            ..
        } => Route::Leave((command_id, identity(room_id, incarnation_id))),
        ClientMessage::Rebuy { .. } => return Err(ProtocolError::IllegalAction {}),
    })
}
