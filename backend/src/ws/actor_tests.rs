use crate as backend;
use crate::auth::test_database as database;
#[path = "../../tests/support/actor_fake.rs"]
mod fake;

use super::{
    actor::RoomActor,
    admission::{AdmissionContext, CreateRoom},
    clock::TokioClock,
    commands::{ActorError, Message, SystemCommand},
    registry::RoomRegistry,
    settings::{RoomSettings, RoomSettingsInput},
};
use crate::{
    auth::{
        AuthMutation, AuthRuntime, Mutation, MutationProof, RequestPolicy, SystemClock,
        TransportSecurity,
    },
    db::Database,
    engine::{
        ids::{HandId, TurnId},
        money::Revision,
        outcome::{OutcomeIdentity, PayloadHash},
        traits::GameEngine,
    },
};
use std::{sync::Arc, time::Duration};
use tokio::sync::oneshot;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[path = "actor_close_auth_tests.rs"]
mod close_auth_tests;
#[path = "actor_close_drain_tests.rs"]
mod close_drain_tests;
#[path = "actor_close_tests.rs"]
mod close_tests;
#[path = "actor_departure_tests.rs"]
mod departure_tests;
#[path = "actor_settings_tests.rs"]
mod settings_tests;

pub(super) struct Fixture {
    actor: RoomActor<fake::FakeGame>,
    pub(super) member: super::RoomHandle,
    runtime: AuthRuntime,
    database: Database,
    _disk: database::TemporaryDatabase,
}

impl Fixture {
    pub(super) async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (fixture, _, _) = Self::with_service().await?;
        Ok(fixture)
    }

    async fn with_service() -> Result<
        (
            Self,
            crate::auth::AuthService,
            super::mailbox::ActorHandle<fake::FakeGame>,
        ),
        Box<dyn std::error::Error>,
    > {
        Self::with_clock(Arc::new(SystemClock)).await
    }

    async fn with_clock(
        clock: Arc<dyn crate::auth::Clock>,
    ) -> Result<
        (
            Self,
            crate::auth::AuthService,
            super::mailbox::ActorHandle<fake::FakeGame>,
        ),
        Box<dyn std::error::Error>,
    > {
        let disk = database::TemporaryDatabase::new()?;
        let database = Database::open(&disk.path()).await?;
        let origin = "https://poker.example";
        let (service, runtime) = AuthRuntime::start(
            &database,
            RequestPolicy::new(origin, TransportSecurity::Https)?,
            clock,
        )
        .await?;
        let address = "127.0.0.1".parse()?;
        let bootstrap = service.session(None, address).await?;
        let token = bootstrap.token;
        let guest = service
            .mutate(AuthMutation {
                proof: MutationProof::new(
                    token.clone(),
                    [origin, "application/json", token.csrf().expose()],
                )?,
                mutation: Mutation::Guest,
                address,
            })
            .await?;
        let registry = RoomRegistry::new(database.clone(), service.clone());
        let member = registry
            .create(
                AdmissionContext {
                    token: guest.token,
                    address,
                },
                CreateRoom {
                    settings: RoomSettings::parse(RoomSettingsInput::defaults("Unit")?)?,
                    password: None,
                },
            )
            .await?
            .handle;
        drop(registry);
        let (actor, handle, _) =
            RoomActor::attach(&member, fake::FakeGame::new, Arc::new(TokioClock))?;
        Ok((
            Self {
                actor,
                member,
                runtime,
                database,
                _disk: disk,
            },
            service,
            handle,
        ))
    }

    fn start(&mut self) -> Result<(), ActorError> {
        let (reply, mut receiver) = oneshot::channel();
        self.actor
            .dispatch(Message::Start(self.member.session.clone(), reply))?;
        receiver.try_recv().map_err(|_| ActorError::Invariant)??;
        Ok(())
    }

    pub(super) async fn close(mut self) -> TestResult {
        drop(self.actor);
        self.runtime.shutdown().await?;
        self.database.pool().close().await;
        Ok(())
    }
}

#[tokio::test]
async fn old_hand_turn_and_generation_notifications_are_no_ops() -> TestResult {
    let mut fixture = Fixture::new().await?;
    tokio::time::pause();
    fixture.start()?;
    let first = fixture.actor.turn.ok_or(ActorError::Stale)?;
    fixture.actor.system(SystemCommand::Timeout(first))?;
    assert_eq!(fixture.actor.revision.value(), 1);
    tokio::time::advance(Duration::from_secs(30)).await;
    for stale in [
        super::commands::Turn {
            hand: HandId::from_uuid(Uuid::nil()),
            ..first
        },
        super::commands::Turn {
            id: TurnId::from_uuid(Uuid::nil()),
            ..first
        },
        super::commands::Turn {
            generation: 0,
            ..first
        },
    ] {
        fixture.actor.system(SystemCommand::Timeout(stale))?;
        assert_eq!(fixture.actor.revision.value(), 1);
    }
    fixture.actor.system(SystemCommand::Timeout(first))?;
    let second = fixture.actor.turn.ok_or(ActorError::Stale)?;
    assert_eq!(fixture.actor.engine.project_for(first.player)?.steps, 1);
    let projected =
        <fake::Adapter as crate::protocol::adapter::RoomAdapter<fake::FakeGame>>::encode_view(
            fixture.actor.engine.project_for(first.player)?,
        );
    assert_eq!(projected.recipient, first.player);
    assert_ne!(second.id, first.id);
    tokio::time::advance(Duration::from_secs(30)).await;
    fixture.actor.system(SystemCommand::Timeout(first))?;
    assert_eq!(fixture.actor.revision.value(), 2);
    assert_eq!(fixture.actor.turn, Some(second));
    tokio::time::resume();
    fixture.close().await
}

#[tokio::test]
async fn exhausted_revision_or_generation_refuses_mutation() -> TestResult {
    let mut fixture = Fixture::new().await?;
    for (revision, generation) in [(u64::MAX, 0), (0, u64::MAX)] {
        fixture.actor.revision = Revision::new(revision);
        fixture.actor.generation = generation;
        assert!(matches!(fixture.start(), Err(ActorError::Invariant)));
        assert!(fixture.actor.turn.is_none());
        assert_eq!(fixture.actor.revision.value(), revision);
        assert_eq!(fixture.actor.generation, generation);
    }
    fixture.close().await
}

#[tokio::test]
async fn repeated_and_old_storage_receipts_cannot_commit_another_hand() -> TestResult {
    let mut fixture = Fixture::new().await?;
    fixture.start()?;
    let turn = fixture.actor.turn.ok_or(ActorError::Stale)?;
    let (reply, mut receiver) = oneshot::channel();
    fixture.actor.dispatch(Message::Action {
        session: fixture.member.session.clone(),
        context: super::commands::ActionContext {
            room: fixture.member.identity(),
            revision: fixture.actor.revision,
            hand: turn.hand,
            turn: turn.id,
        },
        action: fake::Action::Finish {},
        reply,
    })?;
    receiver.try_recv()??;
    let identity = fixture
        .actor
        .engine
        .pending_outcome()
        .ok_or(ActorError::Invariant)?
        .identity();
    let wrong = OutcomeIdentity::new(identity.hand_id(), PayloadHash::from_bytes([0; 32]));
    fixture.actor.system(SystemCommand::Storage {
        expected: identity,
        received: wrong,
    })?;
    assert!(fixture.actor.engine.pending_outcome().is_some());
    fixture.actor.system(SystemCommand::Storage {
        expected: identity,
        received: identity,
    })?;
    let committed = fixture.actor.revision;
    fixture.actor.system(SystemCommand::Storage {
        expected: identity,
        received: identity,
    })?;
    assert_eq!(fixture.actor.revision, committed);
    fixture.start()?;
    let next = fixture.actor.turn;
    fixture.actor.system(SystemCommand::Storage {
        expected: identity,
        received: identity,
    })?;
    fixture.actor.system(SystemCommand::Timeout(turn))?;
    assert_eq!(fixture.actor.turn, next);
    assert_eq!(fixture.actor.revision, committed.checked_next()?);
    fixture.close().await
}
