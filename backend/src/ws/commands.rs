//! Typed mailbox vocabulary. System messages have no public construction path.
//!
//! ```compile_fail
//! use openholdem_backend::ws::commands::SystemCommand;
//! ```

use super::{RoomIdentity, game::RoomGame};
use crate::{
    auth::SessionLease,
    engine::{
        errors::EngineError,
        ids::{HandId, PlayerId, TurnId},
        money::Revision,
    },
};
use tokio::{sync::oneshot, time::Instant};

/// Context observed in a recipient snapshot, never identity authority.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionContext {
    /// Exact room incarnation.
    pub room: RoomIdentity,
    /// Expected revision.
    pub revision: Revision,
    /// Expected hand.
    pub hand: HandId,
    /// Expected action opportunity.
    pub turn: TurnId,
}

/// One authoritative action opportunity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Turn {
    /// Frozen hand identity.
    pub hand: HandId,
    /// Fresh identity even when the same principal acts again.
    pub id: TurnId,
    /// Timer generation, checked rather than wrapping.
    pub generation: u64,
    /// Engine-selected acting principal.
    pub player: PlayerId,
    /// Monotonic authoritative deadline.
    pub deadline: Instant,
}

/// Sanitized actor failures, with no engine state or private cards.
#[derive(Debug, thiserror::Error)]
pub enum ActorError {
    /// The bounded mailbox cannot accept another request.
    #[error("room inbox full")]
    Busy,
    /// Actor is stopped or no longer attached.
    #[error("room actor closed")]
    Closed,
    /// Session or room membership does not authorize this operation.
    #[error("room operation forbidden")]
    Forbidden,
    /// A hand, turn, room incarnation or revision is stale.
    #[error("stale action context")]
    Stale,
    /// Pending outcome cannot be bypassed.
    #[error("settlement pending")]
    Settling,
    /// Terminal-hand preparation failed before a durable outcome existed.
    #[error("settlement preparation failed: {0}")]
    SettlementPlanning(#[source] Box<dyn std::error::Error + Send + Sync>),
    /// Effective administration pause prevents a new hand.
    #[error("room paused")]
    Paused,
    /// Native departure cannot release the room's final member.
    #[error("departure would orphan room")]
    WouldOrphanRoom,
    /// Entropy, clock, revision or trusted integration invariant failed.
    #[error("room invariant failed")]
    Invariant,
    /// Game rejected the operation without mutation.
    #[error("game rejected operation")]
    Engine(#[from] EngineError),
}

/// Recipient projection plus room-owned synchronization metadata.
#[derive(Debug)]
pub struct Snapshot<View> {
    /// Public room lifetime.
    pub room: RoomIdentity,
    /// Checked room revision.
    pub revision: Revision,
    /// Current action opportunity, absent while settling.
    pub turn: Option<Turn>,
    /// Whether the engine is preparing or awaiting acknowledgement of an outcome.
    pub settling: bool,
    /// Actor-authoritative phase including administration overlays.
    pub phase: crate::protocol::dto::views::Phase,
    /// Only this recipient's projected view.
    pub view: View,
}

/// Accepted native cash-out; the departing membership lease is already released.
#[derive(Debug)]
pub struct DepartureReceipt {
    /// Single resulting membership revision.
    pub revision: Revision,
    /// The remaining authoritative administrator.
    pub admin: PlayerId,
    /// Exact ephemeral balance removed from the engine.
    pub released_balance: super::game::SeatBalance,
}

pub(super) struct DepartureRequest {
    pub session: SessionLease,
    pub seal: Option<super::ingress::SealAttempt>,
    pub reply: oneshot::Sender<Result<DepartureReceipt, ActorError>>,
}

pub(super) enum Message<Engine: RoomGame> {
    BeginWireSettings(super::wire_settings::BeginWireSettings<Engine>),
    Close(SessionLease, oneshot::Sender<Result<Revision, ActorError>>),
    Depart(DepartureRequest),
    CheckSettings(SessionLease, oneshot::Sender<Result<(), ActorError>>),
    ReplaceSettings {
        session: SessionLease,
        prepared: super::PreparedSettings<Engine>,
        reply: oneshot::Sender<Result<Revision, ActorError>>,
    },
    PublicSummary(super::lobby::SummaryRequest),
    Start(SessionLease, oneshot::Sender<Result<Revision, ActorError>>),
    Admin {
        session: SessionLease,
        command: super::admin::AdminCommand,
        reply: oneshot::Sender<Result<Revision, ActorError>>,
    },
    Action {
        session: SessionLease,
        context: ActionContext,
        action: Engine::Action,
        reply: oneshot::Sender<Result<Revision, ActorError>>,
    },
    Snapshot(
        SessionLease,
        oneshot::Sender<Result<Snapshot<Engine::View>, ActorError>>,
    ),
    Admit(super::ownership::AdmissionRequest),
    Wire(super::transport::WireRequest<crate::protocol::dto::PlayerAction>),
    System(SystemCommand),
}

#[derive(Clone, Copy)]
pub(super) enum SystemCommand {
    Timeout(Turn),
    EmptyTimeout(super::actor_empty::EmptyDeadline),
}
