//! Per-membership enqueue ordering. Sealing does not release or retire membership.

use super::{RoomHandle, RoomIdentity, commands::ActorError, delivery::Delivery};
use crate::engine::ids::PlayerId;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct MembershipIdentity {
    pub room: RoomIdentity,
    pub player: PlayerId,
    generation: u64,
}

#[derive(Debug)]
pub(super) struct IngressGate {
    pub identity: MembershipIdentity,
    state: Mutex<IngressState>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SealAttempt {
    membership: MembershipIdentity,
    number: u64,
}

#[derive(Debug, Default)]
struct IngressState {
    last_attempt: u64,
    sealed: Option<SealAttempt>,
}

impl IngressGate {
    pub fn new(room: RoomIdentity, player: PlayerId, generation: u64) -> Arc<Self> {
        Arc::new(Self {
            identity: MembershipIdentity {
                room,
                player,
                generation,
            },
            state: Mutex::default(),
        })
    }

    pub fn enqueue(&self, send: impl FnOnce() -> Result<(), ActorError>) -> Result<(), ActorError> {
        let state = self.state.lock().map_err(|_| ActorError::Invariant)?;
        if state.sealed.is_some() {
            return Err(ActorError::Forbidden);
        }
        let result = send();
        drop(state);
        result
    }

    pub fn seal<Output>(
        &self,
        send: impl FnOnce(SealAttempt) -> Result<Output, ActorError>,
    ) -> Result<Output, ActorError> {
        let mut state = self.state.lock().map_err(|_| ActorError::Invariant)?;
        if state.sealed.is_some() {
            return Err(ActorError::Forbidden);
        }
        state.last_attempt = state
            .last_attempt
            .checked_add(1)
            .ok_or(ActorError::Invariant)?;
        let attempt = SealAttempt {
            membership: self.identity,
            number: state.last_attempt,
        };
        let result = send(attempt)?;
        state.sealed = Some(attempt);
        drop(state);
        Ok(result)
    }

    pub fn check_seal(&self, attempt: SealAttempt) -> Result<(), ActorError> {
        let sealed = self.state.lock().map_err(|_| ActorError::Invariant)?.sealed;
        if sealed != Some(attempt) {
            return Err(ActorError::Forbidden);
        }
        Ok(())
    }

    pub fn reject_seal(&self, attempt: SealAttempt) -> Result<(), ActorError> {
        let mut state = self.state.lock().map_err(|_| ActorError::Invariant)?;
        if state.sealed == Some(attempt) {
            state.sealed = None;
        }
        drop(state);
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub(super) struct MemberIngress {
    pub member: RoomHandle,
    pub gate: Arc<IngressGate>,
}

impl MemberIngress {
    pub fn new(member: RoomHandle) -> Result<Self, ActorError> {
        if !member.session.is_valid() {
            return Err(ActorError::Forbidden);
        }
        let owner = member
            .room
            .owner
            .lock()
            .map_err(|_| ActorError::Invariant)?;
        let gate = owner.ingress(member.session.principal().player_id())?;
        drop(owner);
        Ok(Self { member, gate })
    }

    pub fn submit(
        &self,
        delivery: &Delivery,
        send: impl FnOnce() -> Result<(), ActorError>,
    ) -> Result<(), ActorError> {
        self.gate.enqueue(|| {
            self.check_current()?;
            if !delivery.bind_member(self.clone()) {
                return Err(ActorError::Forbidden);
            }
            send()
        })
    }

    pub fn seal(
        &self,
        send: impl FnOnce(SealAttempt) -> Result<(), ActorError>,
    ) -> Result<(), ActorError> {
        self.gate.seal(|attempt| {
            self.check_current()?;
            send(attempt)
        })
    }

    pub fn seal_wire(
        &self,
        delivery: &Delivery,
        send: impl FnOnce(SealAttempt) -> Result<(), ActorError>,
    ) -> Result<(), ActorError> {
        self.seal(|attempt| {
            if !delivery.bind_member(self.clone()) {
                return Err(ActorError::Forbidden);
            }
            send(attempt)
        })
    }

    fn check_current(&self) -> Result<(), ActorError> {
        let current = Self::new(self.member.clone())?;
        if current.gate.identity != self.gate.identity {
            return Err(ActorError::Forbidden);
        }
        Ok(())
    }
}
