//! Session-bound requests to a bounded room inbox.

use super::{
    RoomHandle,
    admission::AdmissionError,
    commands::{ActionContext, ActorError, Message, Snapshot},
    game::RoomGame,
    ownership::{AdmissionPort, AdmissionRequest},
};
use crate::{engine::money::Revision, protocol::adapter::RoomAdapter};
use std::fmt;
use tokio::sync::{mpsc, oneshot};

/// Cloneable command destination. Public IDs alone grant no authority.
pub struct ActorHandle<Engine: RoomGame> {
    pub(super) sender: mpsc::Sender<Message<Engine>>,
    pub(super) room: super::RoomIdentity,
}

impl<Engine: RoomGame> Clone for ActorHandle<Engine> {
    fn clone(&self) -> Self {
        Self {
            sender: self.sender.clone(),
            room: self.room,
        }
    }
}

impl<Engine: RoomGame> fmt::Debug for ActorHandle<Engine> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ActorHandle")
            .finish_non_exhaustive()
    }
}

impl<Engine: RoomGame> ActorHandle<Engine> {
    /// Requests a first or subsequent hand using current engine-owned balances.
    /// # Errors
    /// Rejects non-admin, invalid session, active hand or exhausted mailbox.
    /// # Cancel Safety
    /// Once enqueued, cancellation abandons only the reply, never the accepted operation.
    pub async fn start(&self, member: &RoomHandle) -> Result<Revision, ActorError> {
        self.check_room(member)?;
        let (reply, receiver) = oneshot::channel();
        self.send(Message::Start(member.session.clone(), reply))?;
        receiver.await.map_err(|_| ActorError::Closed)?
    }

    /// Converts only an explicit action DTO, retaining separately authenticated authority.
    /// # Errors
    /// Rejects conversion, stale context, invalid authority or full mailbox.
    /// # Cancel Safety
    /// Once enqueued, abandoning a reply cannot undo an action.
    pub async fn action<Adapter: RoomAdapter<Engine>>(
        &self,
        member: &RoomHandle,
        request: (ActionContext, Adapter::ClientAction),
    ) -> Result<Revision, ActorError> {
        let (context, action) = request;
        self.check_room(member)?;
        let action = Adapter::decode_action(action)?;
        let (reply, receiver) = oneshot::channel();
        self.send(Message::Action {
            session: member.session.clone(),
            context,
            action,
            reply,
        })?;
        receiver.await.map_err(|_| ActorError::Closed)?
    }

    /// Reads a fresh recipient projection through the serialized owner.
    /// # Errors
    /// Rejects invalid membership/session, closed actor or bounded inbox overflow.
    pub async fn snapshot<Adapter: RoomAdapter<Engine>>(
        &self,
        member: &RoomHandle,
    ) -> Result<Snapshot<Adapter::ClientView>, ActorError> {
        self.check_room(member)?;
        let (reply, receiver) = oneshot::channel();
        self.send(Message::Snapshot(member.session.clone(), reply))?;
        let snapshot = receiver.await.map_err(|_| ActorError::Closed)??;
        Ok(Snapshot {
            room: snapshot.room,
            revision: snapshot.revision,
            turn: snapshot.turn,
            settling: snapshot.settling,
            view: Adapter::encode_view(snapshot.view),
        })
    }

    pub(super) fn send(&self, message: Message<Engine>) -> Result<(), ActorError> {
        self.sender.try_send(message).map_err(|error| match error {
            mpsc::error::TrySendError::Full(_) => ActorError::Busy,
            mpsc::error::TrySendError::Closed(_) => ActorError::Closed,
        })
    }

    fn check_room(&self, member: &RoomHandle) -> Result<(), ActorError> {
        if member.identity() != self.room {
            return Err(ActorError::Forbidden);
        }
        Ok(())
    }
}

impl<Engine: RoomGame + 'static> AdmissionPort for ActorHandle<Engine> {
    fn summary(&self, request: super::lobby::SummaryRequest) -> Result<(), AdmissionError> {
        self.send(Message::PublicSummary(request))
            .map_err(|_| AdmissionError::Unavailable)
    }

    fn submit(&self, request: AdmissionRequest) -> Result<(), AdmissionError> {
        self.sender
            .try_send(Message::Admit(request))
            .map_err(|error| match error {
                mpsc::error::TrySendError::Full(_) => AdmissionError::Limited,
                mpsc::error::TrySendError::Closed(_) => AdmissionError::Room,
            })
    }
}
