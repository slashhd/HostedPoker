//! Sole synchronous engine owner, driven by one bounded mailbox and trusted clocks.

use super::{
    RoomHandle,
    clock::MonotonicClock,
    commands::{ActorError, Message, SystemCommand, Turn},
    game::{RoomGame, SeatGrant},
    handle::Room,
    mailbox::ActorHandle,
    ownership::OwnerState,
    settings::RoomSettings,
    settlement_port::SettlementRequest,
};
use crate::{
    auth::SeatLease,
    engine::{
        ids::{HandId, PlayerId},
        money::{ChipAmount, Revision},
        participants::Participant,
    },
};
use std::{collections::BTreeMap, fmt, sync::Arc};
use tokio::sync::mpsc;

pub(super) struct ActorMember {
    pub active: bool,
    pub deliveries: super::actor_retirement::MemberDeliveries,
    pub ingress: Arc<super::ingress::IngressGate>,
    pub index: u32,
    pub admin: bool,
    pub lease: SeatLease,
    pub presence_order: u64,
}

/// Owned actor task. Run it under the application's task supervisor.
/// Dropping it closes the room and releases its retained auth reservations.
pub struct RoomActor<Engine: RoomGame> {
    #[cfg(test)]
    pub(super) settings_probe: Option<Arc<super::runtime::settings_test_probe::Probe>>,
    pub(super) room: Arc<Room>,
    pub(super) engine: Engine,
    pub(super) settings: RoomSettings,
    pub(super) members: BTreeMap<PlayerId, ActorMember>,
    pub(super) next_presence_order: u64,
    pub(super) circulating: ChipAmount,
    pub(super) revision: Revision,
    pub(super) hand: Option<HandId>,
    pub(super) turn: Option<Turn>,
    pub(super) result_hold: Option<super::actor_result_hold::ResultHold>,
    pub(super) generation: u64,
    pub(super) empty: super::actor_empty::EmptyRoom,
    pub(super) control: super::admin::Control,
    pub(super) close_intent: Option<super::actor_close::CloseIntent>,
    pub(super) close_completed: bool,
    pub(super) clock: Arc<dyn MonotonicClock>,
    pub(super) inbox: mpsc::Receiver<Message<Engine>>,
    pub(super) settlements: mpsc::Sender<SettlementRequest>,
    pub(super) settlement_clock: Option<Arc<dyn crate::auth::Clock>>,
    pub(super) frozen_hand: Option<Arc<crate::db::hands::FrozenHand>>,
    pub(super) completion_ledger: Option<Arc<std::sync::Mutex<super::runtime::durable::Ledger>>>,
    pub(super) settlement: super::actor_settlement::SettlementTracker,
    pub(super) wire_settings: super::wire_settings::WireSettingsPending<Engine>,
    pub(super) projector: Option<super::transport::Projector<Engine::View>>,
    pub(super) decoder: Option<super::transport::Decoder<Engine>>,
    pub(super) subscribers: Vec<std::sync::Weak<super::delivery::Delivery>>,
}

impl<Engine: RoomGame> fmt::Debug for RoomActor<Engine> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RoomActor")
            .field("room", &self.room.identity)
            .finish_non_exhaustive()
    }
}

impl<Engine: RoomGame + 'static> RoomActor<Engine> {
    /// Atomically transfers a lobby's membership to one freshly constructed engine.
    /// The factory receives initial grants only; subsequent joins use this actor's inbox.
    /// # Errors
    /// Rejects expired/non-admin authority, duplicate attachment or factory rejection.
    pub fn attach(
        owner: &RoomHandle,
        factory: impl FnOnce(&RoomSettings, &[SeatGrant]) -> Result<Engine, ActorError>,
        clock: Arc<dyn MonotonicClock>,
    ) -> Result<(Self, ActorHandle<Engine>, mpsc::Receiver<SettlementRequest>), ActorError> {
        let mut boundary = owner.room.owner.lock().map_err(|_| ActorError::Invariant)?;
        let OwnerState::Lobby(members) = &boundary.state else {
            return Err(ActorError::Closed);
        };
        if !owner.session.is_valid()
            || !members
                .seats
                .get(&owner.session.principal().player_id())
                .is_some_and(|member| member.seat.admin)
        {
            return Err(ActorError::Forbidden);
        }
        let grants: Vec<_> = members
            .seats
            .values()
            .map(|member| SeatGrant {
                index: member.seat.index,
                participant: Participant::new(
                    member.seat.player_id,
                    super::actor_members::user_id(member.lease.principal()),
                    member.seat.stack,
                ),
                inventory: member.seat.inventory.clone(),
            })
            .collect();
        let settings = boundary.settings.clone();
        let engine = factory(&settings, &grants)?;
        let mut seats = BTreeMap::new();
        for member in members.seats.values() {
            let balance = engine.balance(member.seat.player_id)?;
            if balance.stack != member.seat.stack || balance.inventory != member.seat.inventory {
                return Err(ActorError::Invariant);
            }
            seats.insert(member.seat.player_id, member.seat.clone());
        }
        let circulating = members.circulating;
        let ingress = members
            .seats
            .iter()
            .map(|(player, member)| (*player, Arc::clone(&member.ingress)))
            .collect();
        let (sender, inbox) = mpsc::channel(256);
        let handle = ActorHandle {
            sender,
            room: owner.room.identity,
        };
        let (settlements, receiver) = mpsc::channel(1);
        let previous = std::mem::replace(
            &mut boundary.state,
            OwnerState::Running {
                port: Arc::new(handle.clone()),
                transport: None,
                seats,
                ingress,
                circulating,
            },
        );
        drop(boundary);
        let OwnerState::Lobby(members) = previous else {
            return Err(ActorError::Invariant);
        };
        Ok((
            Self {
                #[cfg(test)]
                settings_probe: None,
                room: Arc::clone(&owner.room),
                engine,
                settings,
                next_presence_order: members.next_presence_order,
                members: members
                    .seats
                    .into_iter()
                    .map(|(player, member)| (player, ActorMember::from(member)))
                    .collect(),
                circulating,
                revision: Revision::new(0),
                hand: None,
                turn: None,
                result_hold: None,
                generation: 0,
                empty: super::actor_empty::EmptyRoom::default(),
                control: super::admin::Control::Running,
                close_intent: None,
                close_completed: false,
                clock,
                inbox,
                settlements,
                settlement_clock: None,
                frozen_hand: None,
                completion_ledger: None,
                settlement: super::actor_settlement::SettlementTracker::Idle,
                wire_settings: super::wire_settings::WireSettingsPending::Idle,
                projector: None,
                decoder: None,
                subscribers: Vec::new(),
            },
            handle,
            receiver,
        ))
    }

    /// Services snapshots while a settlement dependency is pending; never awaits DB/network IO.
    /// # Errors
    /// Stops on a trusted engine/clock/publication invariant failure.
    pub async fn run(mut self) -> Result<(), ActorError> {
        #[cfg(test)]
        if let Some(probe) = &self.settings_probe {
            probe.before_inbox().await;
        }
        let mut inbox_open = true;
        loop {
            if self.completion_ledger.is_some() {
                self.engine.enable_sliced_settlement();
            }
            self.retain_planning()?;
            if !inbox_open && !self.engine.settlement_planning() {
                return Ok(());
            }
            let turn = self.turn;
            let empty = self.empty.deadline;
            let result_deadline = self.result_hold.as_ref().map(|hold| hold.deadline);
            let had_close_intent = self.close_intent.is_some();
            tokio::select! {
                message = self.inbox.recv(), if inbox_open => match message {
                    Some(message) => self.dispatch(message)?,
                    None => inbox_open = false,
                },
                () = std::future::ready(()), if self.engine.settlement_planning() => {
                    self.advance_settlement()?;
                    tokio::task::yield_now().await;
                },
                () = wait_turn(turn) => {
                    let Some(turn) = turn else { return Err(ActorError::Invariant); };
                    self.dispatch(Message::System(SystemCommand::Timeout(turn)))?;
                },
                () = super::actor_empty::wait_empty(empty) => {
                    let notification = empty.ok_or(ActorError::Invariant)?;
                    self.dispatch(Message::System(SystemCommand::EmptyTimeout(notification)))?;
                },
                () = super::actor_result_hold::wait_result_hold(result_deadline) => {
                    self.expire_result_hold()?;
                },
                completion = self.settlement.wait() => {
                    self.complete_settlement(completion)?;
                },
                completion = self.wire_settings.wait() => {
                    #[cfg(test)]
                    if let super::wire_settings::WireSettingsPending::InFlight(request) = &self.wire_settings
                        && let Some(probe) = &request.lease.probe {
                        probe.before_completion().await;
                    }
                    self.complete_wire_settings(completion)?;
                },
            }
            if !had_close_intent && self.close_intent.is_some() {
                self.reject_wire_settings();
            }
            if self.finalize_close()? {
                return Ok(());
            }
            if !had_close_intent && self.close_intent.is_some() {
                self.publish_transport(crate::protocol::events::ChangeKind::StateChanged);
            }
        }
    }
}

impl<Engine: RoomGame> Drop for RoomActor<Engine> {
    fn drop(&mut self) {
        if self.close_completed {
            return;
        }
        if let Some(sink) = self
            .close_intent
            .as_ref()
            .and_then(|intent| intent.requester.as_ref())
            .and_then(std::sync::Weak::upgrade)
        {
            sink.close();
        }
        for sink in self.subscribers.iter().filter_map(std::sync::Weak::upgrade) {
            sink.close();
        }
        let mut owner = match self.room.owner.lock() {
            Ok(owner) => owner,
            Err(poisoned) => poisoned.into_inner(),
        };
        owner.state = OwnerState::Stopped;
        drop(owner);
        self.room.notify_lobby();
    }
}

async fn wait_turn(turn: Option<Turn>) {
    match turn {
        Some(turn) => tokio::time::sleep_until(turn.deadline).await,
        None => std::future::pending().await,
    }
}
