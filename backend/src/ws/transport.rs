//! Typed actor publication bridge; only recipient projections cross this boundary.

use super::{
    commands::{ActionContext, ActorError, Message, Snapshot},
    delivery::Delivery,
    game::RoomGame,
    mailbox::ActorHandle,
    settings::RoomSettings,
};
use crate::{
    auth::SessionLease,
    engine::ids::PlayerId,
    protocol::{
        dto::{PlayerAction, scalars::CommandId, views::RoomSnapshot},
        nlhe::SeatMetadata,
    },
};
use std::{fmt, marker::PhantomData, sync::Arc};

/// Public room facts supplied by the sole actor owner to a projection adapter.
#[derive(Debug)]
pub struct RoomFacts {
    /// Member-only access metadata, without password material.
    pub access: crate::protocol::dto::access::RoomAccess,
    /// Current immutable settings.
    pub settings: RoomSettings,
    /// Actor-authorized administrator.
    pub admin: PlayerId,
    /// Public identity metadata, without account credentials.
    pub seats: Vec<SeatMetadata>,
}

/// Explicit adapter from game-specific actions and already masked views to the wire.
pub trait TransportAdapter<Engine: RoomGame>: Send + Sync + 'static {
    /// Parses wager intent without selecting its acting principal.
    /// # Errors
    /// Rejects unsupported or malformed intent.
    fn decode(action: PlayerAction, view: Engine::View) -> Result<Engine::Action, ActorError>;
    /// Encodes only a recipient projection, never authoritative game state.
    /// # Errors
    /// Rejects inconsistent public metadata.
    fn project(
        snapshot: Snapshot<Engine::View>,
        facts: &RoomFacts,
    ) -> Result<RoomSnapshot, ActorError>;
}

pub(super) type Projector<View> =
    fn(Snapshot<View>, &RoomFacts) -> Result<RoomSnapshot, ActorError>;
pub(super) type Decoder<Engine> =
    fn(
        PlayerAction,
        <Engine as crate::engine::traits::GameEngine>::View,
    ) -> Result<<Engine as crate::engine::traits::GameEngine>::Action, ActorError>;

pub(super) enum Operation<Action> {
    Subscribe,
    Snapshot,
    Start,
    SkipResult(crate::engine::ids::HandId),
    Pause,
    Resume,
    Close,
    SetSitOut(bool),
    LeaveRoom(super::ingress::SealAttempt),
    Action(ActionContext, Action),
}

pub(super) struct WireRequest<Action> {
    pub command: CommandId,
    pub session: SessionLease,
    pub operation: Operation<Action>,
    pub delivery: Arc<Delivery>,
}

pub(super) trait TransportPort: fmt::Debug + Send + Sync {
    fn submit(&self, request: WireRequest<PlayerAction>) -> Result<(), ActorError>;
}

pub(super) struct Port<Engine: RoomGame, Adapter> {
    pub handle: ActorHandle<Engine>,
    pub adapter: PhantomData<Adapter>,
}

impl<Engine: RoomGame, Adapter> fmt::Debug for Port<Engine, Adapter> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("TransportPort")
    }
}

impl<Engine: RoomGame + 'static, Adapter: TransportAdapter<Engine>> TransportPort
    for Port<Engine, Adapter>
{
    fn submit(&self, request: WireRequest<PlayerAction>) -> Result<(), ActorError> {
        self.handle.send(Message::Wire(request))
    }
}
