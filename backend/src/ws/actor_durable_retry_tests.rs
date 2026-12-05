use super::super::{Fixture, TestResult};
use crate::{
    auth::{AuthError, AuthMutation, Clock, Mutation, MutationProof, Timestamp},
    engine::{nlhe::betting::Action, outcome::GameOutcome, traits::GameEngine},
    protocol::dto::views::Phase,
    ws::{
        RoomHandle,
        actor::RoomActor,
        admission::{AdmissionContext, CreateRoom, JoinRoom, JoinTarget},
        clock::TokioClock,
        commands::{ActionContext, Message},
        nlhe::{NlheAction, NlheGame},
        registry::RoomRegistry,
        settings::{RoomSettings, RoomSettingsInput},
    },
};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};
use tokio::sync::{mpsc, oneshot};

#[path = "actor_planning_tests.rs"]
mod planning_tests;

#[derive(Debug)]
struct WallClock(AtomicU64);

impl Clock for WallClock {
    fn now(&self) -> Result<Timestamp, AuthError> {
        Timestamp::new(self.0.load(Ordering::SeqCst))
    }
}

async fn attach(
    fixture: &Fixture,
    service: &crate::auth::AuthService,
) -> Result<(RoomActor<NlheGame>, [RoomHandle; 2]), Box<dyn std::error::Error>> {
    let registry = RoomRegistry::new(fixture.database.clone(), service.clone());
    let mut tokens = Vec::new();
    for address in ["127.0.0.2", "127.0.0.3"] {
        let address = address.parse()?;
        let token = service.session(None, address).await?.token;
        tokens.push(
            service
                .mutate(AuthMutation {
                    proof: MutationProof::new(
                        token.clone(),
                        [
                            "https://poker.example",
                            "application/json",
                            token.csrf().expose(),
                        ],
                    )?,
                    mutation: Mutation::Guest,
                    address,
                })
                .await?
                .token,
        );
    }
    let guest = tokens.pop().ok_or("guest")?;
    let owner = tokens.pop().ok_or("owner")?;
    let context = |token| AdmissionContext {
        token,
        address: "127.0.0.2".parse().expect("test address"),
    };
    let owner = registry
        .create(
            context(owner),
            CreateRoom {
                hidden: false,
                settings: RoomSettings::parse(RoomSettingsInput::defaults("Durable")?)?,
                password: None,
            },
        )
        .await?
        .handle;
    let guest = registry
        .join(
            context(guest),
            JoinRoom {
                target: JoinTarget::Room(owner.identity()),
                password: None,
                buy_in: None,
            },
        )
        .await?
        .handle;
    drop(registry);
    let (actor, _, _) = RoomActor::attach(
        &owner,
        |settings, grants| NlheGame::new(settings, grants, None),
        Arc::new(TokioClock),
    )?;
    Ok((actor, [owner, guest]))
}

fn finish(actor: &mut RoomActor<NlheGame>, members: &[RoomHandle; 2]) -> TestResult {
    let (reply, mut receiver) = oneshot::channel();
    actor.dispatch(Message::Start(members[0].session.clone(), reply))?;
    receiver.try_recv()??;
    let turn = actor.turn.ok_or("turn")?;
    let member = members
        .iter()
        .find(|member| member.session.principal().player_id() == turn.player)
        .ok_or("player")?;
    let (reply, mut receiver) = oneshot::channel();
    actor.dispatch(Message::Action {
        session: member.session.clone(),
        context: ActionContext {
            room: member.identity(),
            revision: actor.revision,
            hand: turn.hand,
            turn: turn.id,
        },
        action: NlheAction {
            action: Action::Fold,
            selection: None,
        },
        reply,
    })?;
    receiver.try_recv()??;
    Ok(())
}

#[tokio::test]
async fn durable_retry_retains_exact_arc_metadata_and_outcome_after_nacks() -> TestResult {
    let (fixture, service, _) = Fixture::with_service().await?;
    fixture
        .verify(move |fixture| {
            Box::pin(async move {
                let (mut actor, members) = attach(fixture, &service).await?;
                let clock = Arc::new(WallClock(AtomicU64::new(1234)));
                let (sender, mut receiver) = mpsc::channel(1);
                actor.enable_durable_settlements(sender, clock.clone());
                finish(&mut actor, &members)?;
                let first = receiver.try_recv()?;
                let frozen = first.frozen_hand().ok_or("frozen")?.clone();
                let outcome = first.outcome().clone();
                assert_eq!(frozen.metadata().room_id, members[0].identity().room_id);
                assert_eq!(
                    frozen.metadata().incarnation_id.0,
                    members[0].identity().incarnation_id
                );
                assert_eq!(frozen.metadata().completed_at.seconds(), 1234);
                assert_eq!(frozen.identity(), outcome.identity());
                assert!(Arc::ptr_eq(
                    actor.frozen_hand.as_ref().ok_or("actor frozen")?,
                    &frozen
                ));
                assert!(first.fail());
                for _ in 0..3 {
                    let completion = actor.settlement.wait().await;
                    actor.complete_settlement(completion)?;
                    assert_eq!(actor.public_phase(), Phase::PersistenceFailed {});
                    let pending = actor.engine.pending_outcome().ok_or("pending")?;
                    assert_eq!(pending.settlement(), &outcome);
                    assert!(Arc::ptr_eq(
                        actor.frozen_hand.as_ref().ok_or("retained")?,
                        &frozen
                    ));
                    clock.0.store(u64::MAX, Ordering::SeqCst);
                    actor.retry_settlement()?;
                    let request = receiver.try_recv()?;
                    assert_eq!(request.outcome(), &outcome);
                    assert!(Arc::ptr_eq(
                        request.frozen_hand().ok_or("retry frozen")?,
                        &frozen
                    ));
                    assert!(request.fail());
                }
                let completion = actor.settlement.wait().await;
                actor.complete_settlement(completion)?;
                actor.retry_settlement()?;
                let request = receiver.try_recv()?;
                assert!(request.acknowledge(outcome.identity()));
                let completion = actor.settlement.wait().await;
                actor.complete_settlement(completion)?;
                assert!(actor.engine.pending_outcome().is_none());
                assert!(actor.frozen_hand.is_none());
                Ok(())
            })
        })
        .await
}

#[tokio::test]
async fn durable_clock_and_construction_failures_remain_visible_without_commit() -> TestResult {
    for seconds in [1234, u64::MAX] {
        Fixture::new()
            .await?
            .verify(move |fixture| {
                Box::pin(async move {
                    let (sender, mut receiver) = mpsc::channel(1);
                    fixture.actor.enable_durable_settlements(
                        sender,
                        Arc::new(WallClock(AtomicU64::new(seconds))),
                    );
                    fixture.start()?;
                    fixture.finish()?;
                    assert!(fixture.actor.retry_settlement().is_err());
                    assert_eq!(fixture.actor.public_phase(), Phase::PersistenceFailed {});
                    assert!(fixture.actor.engine.pending_outcome().is_some());
                    assert!(fixture.actor.frozen_hand.is_none());
                    assert!(receiver.try_recv().is_err());
                    let snapshot = fixture.actor.snapshot(&fixture.member.session)?;
                    assert!(!snapshot.view.committed);
                    Ok(())
                })
            })
            .await?;
    }
    Ok(())
}

#[tokio::test]
async fn durable_full_and_closed_queue_preserve_frozen_outcome_for_manual_retry() -> TestResult {
    let (fixture, service, _) = Fixture::with_service().await?;
    fixture
        .verify(move |fixture| {
            Box::pin(async move {
                for closed in [false, true] {
                    let (mut actor, members) = attach(fixture, &service).await?;
                    let (sender, mut receiver) = mpsc::channel(1);
                    actor.enable_durable_settlements(
                        sender.clone(),
                        Arc::new(WallClock(AtomicU64::new(5678))),
                    );
                    let permit = sender.try_reserve()?;
                    if closed {
                        receiver.close();
                    }
                    finish(&mut actor, &members)?;
                    assert_eq!(actor.public_phase(), Phase::PersistenceFailed {});
                    let frozen = actor.frozen_hand.clone().ok_or("retained frozen")?;
                    let pending = actor.engine.pending_outcome().ok_or("pending")?;
                    let outcome = pending.settlement().clone();
                    assert!(actor.retry_settlement().is_err());
                    assert!(Arc::ptr_eq(
                        actor.frozen_hand.as_ref().ok_or("retained")?,
                        &frozen
                    ));
                    drop(permit);
                    if !closed {
                        actor.retry_settlement()?;
                        let request = receiver.try_recv()?;
                        assert_eq!(request.outcome(), &outcome);
                        assert!(Arc::ptr_eq(
                            request.frozen_hand().ok_or("retry frozen")?,
                            &frozen
                        ));
                    }
                }
                Ok(())
            })
        })
        .await
}
