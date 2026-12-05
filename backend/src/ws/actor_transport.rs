use super::{
    actor::RoomActor,
    admin::AdminCommand,
    commands::ActorError,
    game::RoomGame,
    mailbox::ActorHandle,
    ownership::OwnerState,
    transport::{Operation, Port, RoomFacts, TransportAdapter, WireRequest},
};
use crate::{
    auth::{Principal, SessionLease},
    protocol::{
        dto::{counts::V1, views::RoomSnapshot},
        events::{ChangeKind, CommandStatus, ServerMessage},
        nlhe::SeatMetadata,
    },
};
use std::{marker::PhantomData, sync::Arc};

impl<Engine: RoomGame + 'static> RoomActor<Engine> {
    /// Enables typed WebSocket publication before running this actor.
    /// # Errors
    /// Rejects a foreign handle, stopped room or repeated attachment.
    pub fn enable_transport<Adapter: TransportAdapter<Engine>>(
        &mut self,
        handle: &ActorHandle<Engine>,
    ) -> Result<(), ActorError> {
        if handle.room != self.room.identity || self.projector.is_some() {
            return Err(ActorError::Invariant);
        }
        let mut owner = self.room.owner.lock().map_err(|_| ActorError::Invariant)?;
        let OwnerState::Running { transport, .. } = &mut owner.state else {
            return Err(ActorError::Closed);
        };
        *transport = Some(Arc::new(Port::<Engine, Adapter> {
            handle: handle.clone(),
            adapter: PhantomData,
        }));
        drop(owner);
        self.projector = Some(Adapter::project);
        self.decoder = Some(Adapter::decode);
        Ok(())
    }
}

impl<Engine: RoomGame> RoomActor<Engine> {
    pub(super) fn wire_snapshot(&self, session: &SessionLease) -> Result<RoomSnapshot, ActorError> {
        let snapshot = self.snapshot(session)?;
        let admin = self
            .members
            .iter()
            .find(|(_, member)| member.admin)
            .map(|(player, _)| *player)
            .ok_or(ActorError::Invariant)?;
        let seats = self
            .members
            .iter()
            .map(|(player, member)| {
                let (display_name, guest) = match member.lease.principal() {
                    Principal::Registered { display_name, .. } => (display_name, false),
                    Principal::Guest { display_name, .. } => (display_name, true),
                };
                SeatMetadata {
                    player_id: *player,
                    display_name: display_name.clone(),
                    guest,
                    connected: self.connected(*player),
                }
            })
            .collect();
        let phase = snapshot.phase.clone();
        let mut wire = self.projector.ok_or(ActorError::Invariant)?(
            snapshot,
            &RoomFacts {
                access: self
                    .room
                    .owner
                    .lock()
                    .map_err(|_| ActorError::Invariant)?
                    .access
                    .view(&self.room.code),
                settings: self.settings.clone(),
                admin,
                seats,
            },
        )?;
        wire.phase = phase;
        wire.result_hold = self
            .result_hold
            .as_ref()
            .map(|hold| hold.view(session.principal().player_id()))
            .transpose()?;
        if let Some(identity) = self.settlement.failed() {
            wire.settlement = crate::protocol::dto::views::SettlementStatus::Failed {
                hand_id: identity.hand_id().into(),
            };
        }
        Ok(wire)
    }

    pub(super) fn publish_transport(&mut self, kind: ChangeKind) {
        self.subscribers
            .retain(|sink| sink.upgrade().is_some_and(|sink| sink.is_open()));
        for sink in self.subscribers.iter().filter_map(std::sync::Weak::upgrade) {
            match self.wire_snapshot(&sink.session) {
                Ok(snapshot) => sink.push(&ServerMessage::RoomUpdated {
                    protocol_version: V1,
                    change_kind: kind,
                    snapshot,
                }),
                Err(_) => sink.close(),
            }
        }
    }

    pub(super) fn wire(&mut self, request: WireRequest<crate::protocol::dto::PlayerAction>) {
        if !self.record_delivery(&request.delivery) {
            return;
        }
        let result =
            self.authorize(&request.session)
                .and_then(|_| match request.operation {
                    Operation::Subscribe | Operation::Snapshot => {
                        self.subscribers
                            .retain(|sink| sink.upgrade().is_some_and(|sink| sink.is_open()));
                        if matches!(request.operation, Operation::Subscribe)
                            && !self
                                .subscribers
                                .iter()
                                .any(|sink| sink.ptr_eq(&Arc::downgrade(&request.delivery)))
                        {
                            if self.subscribers.len() >= 512 {
                                return Err(ActorError::Busy);
                            }
                            self.subscribers.push(Arc::downgrade(&request.delivery));
                        }
                        let snapshot = self.wire_snapshot(&request.session)?;
                        request.delivery.push(&ServerMessage::RoomSnapshot {
                            protocol_version: V1,
                            snapshot,
                        });
                        Ok(self.revision)
                    }
                    Operation::Start => self.start(&request.session),
                    Operation::SkipResult(hand) => self.skip_result(&request.session, hand),
                    Operation::SetSitOut(sit_out) => self.set_sit_out(&request.session, sit_out),
                    Operation::LeaveRoom(_) => Err(ActorError::Invariant),
                    Operation::Pause => self.administer(&request.session, AdminCommand::Pause),
                    Operation::Resume => self.administer(&request.session, AdminCommand::Resume),
                    Operation::Close => self
                        .request_close(&request.session, Some(Arc::downgrade(&request.delivery))),
                    Operation::Action(context, action) => {
                        let view = self.snapshot(&request.session)?.view;
                        let action = self.decoder.ok_or(ActorError::Invariant)?(action, view)?;
                        self.action(&request.session, (context, action))
                    }
                });
        let status = match result {
            Ok(_) => CommandStatus::Accepted {},
            Err(error) => CommandStatus::Rejected {
                error: super::codec::actor_error(&error),
            },
        };
        request.delivery.push(&ServerMessage::CommandResult {
            protocol_version: V1,
            command_id: request.command,
            revision: self.revision.into(),
            status,
        });
    }
}
