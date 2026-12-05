use super::{
    RoomIdentity,
    commands::{ActionContext, ActorError},
    delivery::Delivery,
    handler::WsState,
    transport::{Operation, WireRequest},
};
use crate::protocol::{
    dto::{ClientMessage, counts::V1, scalars},
    errors::ProtocolError,
    events::ServerMessage,
};
use std::sync::Arc;

mod routing;

pub(super) const fn actor_error(error: &ActorError) -> ProtocolError {
    match error {
        ActorError::Busy => ProtocolError::RateLimited {},
        ActorError::Closed => ProtocolError::RoomUnavailable {},
        ActorError::Forbidden => ProtocolError::Forbidden {},
        ActorError::Stale => ProtocolError::StaleRevision {},
        ActorError::Settling => ProtocolError::SettlementPending {},
        ActorError::Paused | ActorError::WouldOrphanRoom => ProtocolError::IllegalAction {},
        ActorError::Invariant | ActorError::SettlementPlanning(_) => ProtocolError::Internal {},
        ActorError::Engine(error) => crate::protocol::nlhe::engine_error(error),
    }
}

pub(super) fn dispatch(
    message: ClientMessage,
    state: &WsState,
    delivery: &Arc<Delivery>,
) -> Result<(), ProtocolError> {
    match routing::route(message)? {
        routing::Route::Room((command, room_id, incarnation_id, operation)) => submit(
            state,
            delivery,
            (command, identity(room_id, incarnation_id), operation),
        ),
        routing::Route::Lobby(command_id) => {
            state.registry.subscribe_lobby(command_id, delivery);
            Ok(())
        }
        routing::Route::Settings(intent) => update_settings(state, delivery, intent),
        routing::Route::Leave(intent) => leave_room(state, delivery, intent),
    }
}

fn action_command(
    command: scalars::CommandId,
    room: (scalars::RoomId, scalars::IncarnationId),
    action: (
        scalars::Revision,
        scalars::HandId,
        scalars::TurnId,
        crate::protocol::dto::PlayerAction,
    ),
) -> (
    scalars::CommandId,
    scalars::RoomId,
    scalars::IncarnationId,
    Operation<crate::protocol::dto::PlayerAction>,
) {
    let (room_id, incarnation_id) = room;
    let (revision, hand, turn, action) = action;
    let context = ActionContext {
        room: identity(room_id, incarnation_id),
        revision: revision.0,
        hand: hand.0,
        turn: turn.0,
    };
    (
        command,
        room_id,
        incarnation_id,
        Operation::Action(context, action),
    )
}

fn leave_room(
    state: &WsState,
    delivery: &Arc<Delivery>,
    intent: (crate::protocol::dto::scalars::CommandId, RoomIdentity),
) -> Result<(), ProtocolError> {
    let (command, identity) = intent;
    let member = state.registry.wire_member(&delivery.session, identity)?;
    let port = running_transport(&member.member)?;
    member
        .seal_wire(delivery, |seal| {
            port.submit(WireRequest {
                command,
                session: delivery.session.clone(),
                operation: Operation::LeaveRoom(seal),
                delivery: Arc::clone(delivery),
            })
        })
        .map_err(|error| actor_error(&error))
}

fn update_settings(
    state: &WsState,
    delivery: &Arc<Delivery>,
    intent: super::runtime::settings_lookup::WireSettingsIntent,
) -> Result<(), ProtocolError> {
    state
        .rooms
        .as_ref()
        .ok_or(ProtocolError::IllegalAction {})?
        .wire_settings(delivery, intent)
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
    let member = state.registry.wire_member(&delivery.session, identity)?;
    let port = running_transport(&member.member)?;
    member
        .submit(delivery, || {
            port.submit(WireRequest {
                command,
                session: delivery.session.clone(),
                operation,
                delivery: Arc::clone(delivery),
            })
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
