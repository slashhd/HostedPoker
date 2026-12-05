//! Explicit leave retires authority now and retains unresolved hand accounting.
use super::{
    actor::RoomActor,
    commands::{ActorError, SystemCommand},
    game::{ActionOpportunity, RoomGame},
    ingress::SealAttempt,
    transport::WireRequest,
};
use crate::{
    engine::money::Revision,
    protocol::{
        dto::{PlayerAction, counts::V1},
        events::{ChangeKind, CommandStatus, ServerMessage},
    },
};

enum LeaveFailure {
    Rejected(ActorError),
    Fatal(ActorError),
}

impl From<ActorError> for LeaveFailure {
    fn from(error: ActorError) -> Self {
        Self::Fatal(error)
    }
}

impl<Engine: RoomGame> RoomActor<Engine> {
    pub(super) fn wire_leave(
        &mut self,
        request: &WireRequest<PlayerAction>,
        seal: SealAttempt,
    ) -> Result<(), ActorError> {
        match self.leave_member(request, seal) {
            Ok(()) => Ok(()),
            Err(LeaveFailure::Fatal(error)) => {
                request.delivery.close();
                Err(error)
            }
            Err(LeaveFailure::Rejected(error)) => {
                if let Some(member) = self.members.get(&request.session.principal().player_id())
                    && member.ingress.reject_seal(seal).is_err()
                {
                    request.delivery.close();
                    return Err(ActorError::Invariant);
                }
                request.delivery.push(&ServerMessage::CommandResult {
                    protocol_version: V1,
                    command_id: request.command,
                    revision: self.revision.into(),
                    status: CommandStatus::Rejected {
                        error: super::codec::actor_error(&error),
                    },
                });
                Ok(())
            }
        }
    }

    fn check_leave(
        &self,
        request: &WireRequest<PlayerAction>,
        seal: SealAttempt,
    ) -> Result<crate::engine::ids::PlayerId, ActorError> {
        let player = self.authorize(&request.session)?;
        self.members
            .get(&player)
            .ok_or(ActorError::Forbidden)?
            .ingress
            .check_seal(seal)?;
        self.check_close_intent()?;
        if self.members.values().filter(|member| member.active).count() == 1
            && !self.at_rest()
            && !self.settlement_unresolved()
        {
            return Err(ActorError::WouldOrphanRoom);
        }
        self.revision
            .checked_next()
            .map_err(|_| ActorError::Invariant)?;
        Ok(player)
    }

    fn leave_member(
        &mut self,
        request: &WireRequest<PlayerAction>,
        seal: SealAttempt,
    ) -> Result<(), LeaveFailure> {
        let player = self
            .check_leave(request, seal)
            .map_err(LeaveFailure::Rejected)?;
        if !self.record_delivery(&request.delivery) {
            return Err(LeaveFailure::Rejected(ActorError::Busy));
        }
        if let Some(turn) = self.turn
            && self.clock.now() >= turn.deadline
        {
            self.system(SystemCommand::Timeout(turn))?;
        }
        let (revision, retirement) = if self.members.values().filter(|member| member.active).count()
            == 1
            && self.at_rest()
        {
            let retirement = self.release_final_member(player)?;
            (self.revision, retirement)
        } else if self.between_hands() && !self.settlement_unresolved() {
            let (receipt, retirement) =
                self.release_member(player).map_err(|error| match error {
                    ActorError::Engine(_) => LeaveFailure::Rejected(error),
                    ActorError::Busy
                    | ActorError::Closed
                    | ActorError::Forbidden
                    | ActorError::Stale
                    | ActorError::Settling
                    | ActorError::SettlementPlanning(_)
                    | ActorError::Paused
                    | ActorError::WouldOrphanRoom
                    | ActorError::Invariant => LeaveFailure::Fatal(error),
                })?;
            (receipt.revision, retirement)
        } else {
            self.defer_leave(player)?
        };
        retirement.accept(
            &request.delivery,
            &ServerMessage::CommandResult {
                protocol_version: V1,
                command_id: request.command,
                revision: revision.into(),
                status: CommandStatus::Accepted {},
            },
        );
        retirement.finish();
        Ok(())
    }

    fn defer_leave(
        &mut self,
        player: crate::engine::ids::PlayerId,
    ) -> Result<(Revision, super::actor_retirement::MembershipRetirement), LeaveFailure> {
        let successor = self.successor(player);
        let revision = self
            .revision
            .checked_next()
            .map_err(|_| ActorError::Invariant)?;
        // Prepare fallible turn metadata before mutating the game. Preserved leaves
        // never install it: equality of actor IDs cannot identify an opportunity.
        let transition = self.prepare_transition().map_err(LeaveFailure::Rejected)?;
        let departure = self
            .engine
            .depart_hand(player)
            .map_err(|error| LeaveFailure::Rejected(error.into()))?;
        self.retain_planning()?;
        let retirement = self.retire_member_delivery(player)?;
        let member = self.members.get_mut(&player).ok_or(ActorError::Invariant)?;
        let was_admin = member.admin;
        member.active = false;
        member.admin = false;
        if was_admin && let Some(successor) = successor {
            self.members
                .get_mut(&successor)
                .ok_or(ActorError::Invariant)?
                .admin = true;
        }
        match departure.opportunity {
            ActionOpportunity::Preserved => {
                self.revision = revision;
                self.publish()?;
                self.publish_transport(ChangeKind::StateChanged);
                self.submit_settlement()?;
            }
            ActionOpportunity::Replaced => {
                self.finish_transition(transition, ChangeKind::StateChanged)?;
            }
        }
        Ok((self.revision, retirement))
    }
}
