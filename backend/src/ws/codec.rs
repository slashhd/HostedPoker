use super::{
    RoomIdentity,
    commands::{ActionContext, ActorError},
    delivery::Delivery,
    handler::WsState,
    transport::{Operation, WireRequest},
};
use crate::protocol::{
    dto::{ClientMessage, counts::V1},
    errors::ProtocolError,
    events::ServerMessage,
};
use std::sync::Arc;

pub(super) const fn actor_error(error: &ActorError) -> ProtocolError {
    match error {
        ActorError::Busy => ProtocolError::RateLimited {},
        ActorError::Closed => ProtocolError::RoomUnavailable {},
        ActorError::Forbidden => ProtocolError::Forbidden {},
        ActorError::Stale => ProtocolError::StaleRevision {},
        ActorError::Settling => ProtocolError::SettlementPending {},
        ActorError::Paused | ActorError::WouldOrphanRoom => ProtocolError::IllegalAction {},
        ActorError::Invariant => ProtocolError::Internal {},
        ActorError::Engine(error) => crate::protocol::nlhe::engine_error(error),
    }
}

pub(super) fn dispatch(
    message: ClientMessage,
    state: &WsState,
    delivery: &Arc<Delivery>,
) -> Result<(), ProtocolError> {
    let (command, room_id, incarnation_id, operation) = match message {
        ClientMessage::SubscribeRoom {
            command_id,
            room_id,
            incarnation_id,
            ..
        } => (command_id, room_id, incarnation_id, Operation::Subscribe),
        ClientMessage::RequestSnapshot {
            command_id,
            room_id,
            incarnation_id,
            ..
        } => (command_id, room_id, incarnation_id, Operation::Snapshot),
        ClientMessage::Start {
            command_id,
            room_id,
            incarnation_id,
            ..
        } => (command_id, room_id, incarnation_id, Operation::Start),
        ClientMessage::Pause {
            command_id,
            room_id,
            incarnation_id,
            ..
        } => (command_id, room_id, incarnation_id, Operation::Pause),
        ClientMessage::Resume {
            command_id,
            room_id,
            incarnation_id,
            ..
        } => (command_id, room_id, incarnation_id, Operation::Resume),
        ClientMessage::Close {
            command_id,
            room_id,
            incarnation_id,
            ..
        } => (command_id, room_id, incarnation_id, Operation::Close),
        ClientMessage::PlayerAction {
            command_id,
            room_id,
            incarnation_id,
            revision,
            hand_id,
            turn_id,
            action,
            ..
        } => {
            let context = ActionContext {
                room: RoomIdentity {
                    room_id: room_id.0,
                    incarnation_id: incarnation_id.0,
                },
                revision: revision.0,
                hand: hand_id.0,
                turn: turn_id.0,
            };
            (
                command_id,
                room_id,
                incarnation_id,
                Operation::Action(context, action),
            )
        }
        ClientMessage::Hello { .. } => return Err(ProtocolError::InvalidMessage {}),
        ClientMessage::SubscribeLobby { command_id, .. } => {
            state.registry.subscribe_lobby(command_id, delivery);
            return Ok(());
        }
        ClientMessage::UpdateSettings {
            command_id,
            room_id,
            incarnation_id,
            settings,
            ..
        } => {
            let rooms = state
                .rooms
                .as_ref()
                .ok_or(ProtocolError::IllegalAction {})?;
            return rooms.wire_settings(
                delivery,
                super::runtime::settings_lookup::WireSettingsIntent {
                    command: command_id,
                    room: identity(room_id, incarnation_id),
                    settings,
                },
            );
        }
        ClientMessage::SetSitOut { .. }
        | ClientMessage::LeaveRoom { .. }
        | ClientMessage::Rebuy { .. } => return Err(ProtocolError::IllegalAction {}),
    };
    let room = identity(room_id, incarnation_id);
    submit(state, delivery, (command, room, operation))
}

const fn identity(
    room: crate::protocol::dto::scalars::RoomId,
    incarnation: crate::protocol::dto::scalars::IncarnationId,
) -> RoomIdentity {
    RoomIdentity {
        room_id: room.0,
        incarnation_id: incarnation.0,
    }
}

type RoomCommand = (
    crate::protocol::dto::scalars::CommandId,
    RoomIdentity,
    Operation<crate::protocol::dto::PlayerAction>,
);

fn submit(
    state: &WsState,
    delivery: &Arc<Delivery>,
    routed: RoomCommand,
) -> Result<(), ProtocolError> {
    let (command, identity, operation) = routed;
    let member = state.registry.member(&delivery.session, identity)?;
    let port = running_transport(&member)?;
    if !delivery.bind(member) {
        return Err(ProtocolError::Forbidden {});
    }
    port.submit(WireRequest {
        command,
        session: delivery.session.clone(),
        operation,
        delivery: Arc::clone(delivery),
    })
    .map_err(|error| actor_error(&error))
}

fn running_transport(
    member: &super::RoomHandle,
) -> Result<Arc<dyn super::transport::TransportPort>, ProtocolError> {
    let owner = member
        .room
        .owner
        .lock()
        .map_err(|_| ProtocolError::Internal {})?;
    match &owner.state {
        super::ownership::OwnerState::Running { transport, .. } => {
            transport.clone().ok_or(ProtocolError::RoomUnavailable {})
        }
        super::ownership::OwnerState::Lobby(_)
        | super::ownership::OwnerState::Stopped
        | super::ownership::OwnerState::IntentionalClosed { .. } => {
            Err(ProtocolError::RoomUnavailable {})
        }
    }
}

pub(super) fn error(delivery: &Delivery, error: ProtocolError) {
    delivery.push(&ServerMessage::Error {
        protocol_version: V1,
        error,
    });
}
