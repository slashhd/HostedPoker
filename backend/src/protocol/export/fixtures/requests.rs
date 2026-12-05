use crate::{
    engine::{ids, money},
    protocol::{
        dto::{
            ClientMessage, PlayerAction, counts::V1, rest::RestRequest, scalars::ChipAmount,
            settings::RoomSettings,
        },
        export::ExportError,
    },
};

#[expect(
    clippy::too_many_lines,
    reason = "Explicit typed request fixture data enumerates every version-one command"
)]
pub(super) fn fixtures(
    settings: RoomSettings,
) -> Result<(Vec<ClientMessage>, Vec<RestRequest>), ExportError> {
    let room_id = ids::RoomId::from_uuid(uuid::Uuid::from_u128(2)).into();
    let incarnation_id = uuid::Uuid::from_u128(3).into();
    let hand_id = ids::HandId::from_uuid(uuid::Uuid::from_u128(4)).into();
    let turn_id = ids::TurnId::from_uuid(uuid::Uuid::from_u128(5)).into();
    let command_id = ids::CommandId::from_uuid(uuid::Uuid::from_u128(6)).into();
    let amount = ChipAmount(money::ChipAmount::new(9_007_199_254_740_993)?);
    let client = vec![
        ClientMessage::Hello {
            protocol_version: V1,
            command_id,
            csrf_token: "fixture-only".into(),
        },
        ClientMessage::SubscribeLobby {
            protocol_version: V1,
            command_id,
        },
        ClientMessage::SubscribeRoom {
            protocol_version: V1,
            command_id,
            room_id,
            incarnation_id,
        },
        ClientMessage::PlayerAction {
            protocol_version: V1,
            command_id,
            room_id,
            incarnation_id,
            hand_id,
            turn_id,
            revision: money::Revision::new(u64::MAX).into(),
            action: PlayerAction::Raise {
                to_amount: amount,
                payment_selection: None,
            },
        },
        ClientMessage::RequestSnapshot {
            protocol_version: V1,
            command_id,
            room_id,
            incarnation_id,
        },
        ClientMessage::SetSitOut {
            protocol_version: V1,
            command_id,
            room_id,
            incarnation_id,
            sit_out: true,
        },
        ClientMessage::LeaveRoom {
            protocol_version: V1,
            command_id,
            room_id,
            incarnation_id,
        },
        ClientMessage::Rebuy {
            protocol_version: V1,
            command_id,
            room_id,
            incarnation_id,
            amount,
        },
        ClientMessage::Start {
            protocol_version: V1,
            command_id,
            room_id,
            incarnation_id,
        },
        ClientMessage::SkipResult {
            protocol_version: V1,
            command_id,
            room_id,
            incarnation_id,
            hand_id,
        },
        ClientMessage::Pause {
            protocol_version: V1,
            command_id,
            room_id,
            incarnation_id,
        },
        ClientMessage::Resume {
            protocol_version: V1,
            command_id,
            room_id,
            incarnation_id,
        },
        ClientMessage::Close {
            protocol_version: V1,
            command_id,
            room_id,
            incarnation_id,
        },
        ClientMessage::UpdateSettings {
            access: None,
            protocol_version: V1,
            command_id,
            room_id,
            incarnation_id,
            settings: settings.clone(),
        },
    ];
    let rest = vec![
        RestRequest::Register {
            protocol_version: V1,
            username: "fixture".into(),
            display_name: "Fixture".into(),
            password: "fixture-only-password".into(),
        },
        RestRequest::Login {
            protocol_version: V1,
            username: "fixture".into(),
            password: "fixture-only-password".into(),
        },
        RestRequest::Guest {
            protocol_version: V1,
        },
        RestRequest::Logout {
            protocol_version: V1,
        },
        RestRequest::CreateRoom {
            hidden: None,
            protocol_version: V1,
            command_id,
            settings,
            password: None,
        },
        RestRequest::JoinRoom {
            protocol_version: V1,
            command_id,
            room_id,
            password: None,
            buy_in: amount,
        },
        RestRequest::JoinByCode {
            protocol_version: V1,
            command_id,
            code: "ABCD2345".into(),
            password: None,
            buy_in: Some(amount),
        },
    ];
    Ok((client, rest))
}
