use super::{
    AuthError, Clock, Mutation, MutationProof, Password, Passwords, RequestPolicy, SeatLease,
    Session, SessionLease, SessionToken, sessions::State,
};
use crate::{db::Database, engine::ids::RoomId};
use std::{net::IpAddr, sync::Arc};
use tokio::{
    sync::{OwnedSemaphorePermit, Semaphore, mpsc, oneshot, watch},
    task::JoinHandle,
};

pub(super) enum Command {
    #[cfg(test)]
    AfterCommit(super::sessions::CommitBarrier),
    Session(
        Option<SessionToken>,
        IpAddr,
        oneshot::Sender<Result<Session, AuthError>>,
    ),
    Mutate(AuthMutation, oneshot::Sender<Result<Session, AuthError>>),
    Authenticate(
        SessionToken,
        oneshot::Sender<Result<SessionLease, AuthError>>,
    ),
    Reserve(
        SessionToken,
        RoomId,
        oneshot::Sender<Result<SeatLease, AuthError>>,
    ),
}

pub(super) struct Job {
    pub command: Command,
    pub _permit: OwnedSemaphorePermit,
}

/// Cloneable handle to the single auth-owned membership/lifecycle fence.
#[derive(Debug, Clone)]
pub struct AuthService {
    sender: mpsc::Sender<Job>,
    permits: Arc<Semaphore>,
}

/// Supervisor owner. Retain through application lifetime and explicitly drain at shutdown.
/// Drop requests bounded draining rather than aborting a possibly committed operation.
#[derive(Debug)]
pub struct AuthRuntime {
    shutdown: watch::Sender<bool>,
    worker: JoinHandle<()>,
}

impl AuthRuntime {
    /// Starts one lifecycle owner for the shared database; do not start a second owner for it.
    /// # Errors
    /// Refuses unavailable entropy or password workers during dummy-hash initialization.
    pub async fn start(
        database: &Database,
        policy: RequestPolicy,
        clock: Arc<dyn Clock>,
    ) -> Result<(AuthService, Self), AuthError> {
        let secret = SessionToken::generate()?;
        let dummy = Passwords::hash(Password::account(secret.expose())?).await?;
        let (sender, receiver) = mpsc::channel(128);
        let (shutdown, stopping) = watch::channel(false);
        let permits = Arc::new(Semaphore::new(128));
        let state = State {
            pool: database.pool().clone(),
            clock,
            policy,
            records: std::collections::HashMap::new(),
            seats: std::collections::HashMap::new(),
            limits: super::limits::Limits::default(),
            permits: Arc::clone(&permits),
            dummy: dummy.expose().to_owned(),
            healthy: true,
            #[cfg(test)]
            after_commit: None,
        };
        let worker = tokio::spawn(super::supervisor::run(state, receiver, stopping));
        Ok((AuthService { sender, permits }, Self { shutdown, worker }))
    }

    /// Refuses new jobs, drains accepted work, then revokes every live lease.
    /// The current operation has a 15-second deadline, followed by at most 30 seconds
    /// of queue draining. Deadline failure closes all authority, never returns success.
    /// # Errors
    /// Reports a panicked supervisor; dropping this wait still requests draining.
    pub async fn shutdown(&mut self) -> Result<(), AuthError> {
        self.shutdown.send_replace(true);
        (&mut self.worker).await.map_err(|_| AuthError::Unavailable)
    }
}

impl Drop for AuthRuntime {
    fn drop(&mut self) {
        self.shutdown.send_replace(true);
    }
}

impl AuthService {
    fn submit(&self, command: Command) -> Result<(), AuthError> {
        let permit = Arc::clone(&self.permits).try_acquire_owned().map_err(|_| {
            if self.permits.is_closed() {
                AuthError::Unavailable
            } else {
                AuthError::Limited
            }
        })?;
        self.sender
            .try_send(Job {
                command,
                _permit: permit,
            })
            .map_err(|_| AuthError::Unavailable)
    }

    /// Supplies an existing session or a bounded ten-minute bootstrap session.
    /// # Errors
    /// Refuses rate/capacity limits and storage failure. Unknown tokens get new bootstrap authority only.
    pub async fn session(
        &self,
        token: Option<SessionToken>,
        address: IpAddr,
    ) -> Result<Session, AuthError> {
        let (reply, result) = oneshot::channel();
        self.submit(Command::Session(token, address, reply))?;
        result.await.map_err(|_| AuthError::Unavailable)?
    }

    /// Rotates a principal only under the shared membership fence.
    /// # Errors
    /// Rejects credentials, security proofs, occupied seats, limits and unresolved persistence.
    /// # Cancel Safety
    /// Once submitted, cancellation only discards the reply. The owner completes
    /// durable resolution, old-token invalidation and lease revocation before releasing its fence.
    pub async fn mutate(&self, request: AuthMutation) -> Result<Session, AuthError> {
        let (reply, result) = oneshot::channel();
        self.submit(Command::Mutate(request, reply))?;
        result.await.map_err(|_| AuthError::Unavailable)?
    }

    /// Authenticates from a cookie and returns a revocable, expiring socket lease.
    /// # Errors
    /// Rejects bootstrap, forged, old or expired tokens and unavailable storage.
    pub async fn authenticate(&self, token: SessionToken) -> Result<SessionLease, AuthError> {
        let (reply, result) = oneshot::channel();
        self.submit(Command::Authenticate(token, reply))?;
        result.await.map_err(|_| AuthError::Unavailable)?
    }

    /// Reserves the sole server-wide seat under the same fence as principal rotation.
    /// Rejoining the same room shares its existing reservation; a different room is denied.
    /// Room admission must retain this lease before publishing a seat and drop it on failed admission.
    /// # Errors
    /// Rejects invalid sessions, conflicting seats and bounded capacity exhaustion.
    pub async fn reserve_seat(
        &self,
        token: SessionToken,
        room: RoomId,
    ) -> Result<SeatLease, AuthError> {
        let (reply, result) = oneshot::channel();
        self.submit(Command::Reserve(token, room, reply))?;
        result.await.map_err(|_| AuthError::Unavailable)?
    }
}

/// Fully bounded mutation input passed from trusted HTTP adapters.
#[derive(Debug)]
pub struct AuthMutation {
    /// Origin, JSON content type, cookie and CSRF header.
    pub proof: MutationProof,
    /// Parsed operation without any client-authoritative identity.
    pub mutation: Mutation,
    /// Trusted transport peer address, never an unchecked forwarding header.
    pub address: IpAddr,
}

#[cfg(test)]
#[path = "lifecycle_tests.rs"]
mod tests;
