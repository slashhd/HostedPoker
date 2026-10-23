//! Serialized administration boundaries and settlement-safe pause/resume regressions.

#[path = "support/database.rs"]
mod database;
#[path = "support/admin_edges.rs"]
mod edges;
#[path = "support/actor_fake.rs"]
mod fake;
#[path = "support/rooms.rs"]
mod rooms;
#[path = "support/actor_fixture.rs"]
mod support;

use backend::{
    auth::{AuthError, Clock, Timestamp},
    engine::nlhe::betting::Action,
    protocol::dto::views::Phase,
    ws::{commands::ActorError, nlhe::NlheAdapter},
};
use openholdem_backend as backend;
use rooms::{Fixture, TestResult};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use support::Poker;

#[tokio::test]
async fn pause_between_hands_blocks_start_until_resume() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let poker = Poker::new(&mut fixture).await?;
    let before = poker.snapshot().await?;

    poker.handle.pause(&poker.members[0]).await?;

    let paused = poker.snapshot().await?;
    assert_eq!(paused.phase, Phase::Paused {});
    assert_eq!(paused.revision, before.revision.checked_next()?);
    assert_eq!(paused.view, before.view);
    assert!(matches!(
        poker.handle.start(&poker.members[0]).await,
        Err(ActorError::Paused)
    ));
    assert_eq!(poker.snapshot().await?.revision, paused.revision);
    poker.handle.resume(&poker.members[0]).await?;
    assert_eq!(poker.snapshot().await?.phase, Phase::Waiting {});
    poker.start().await?;
    poker.close().await?;
    fixture.close().await
}

#[tokio::test]
async fn live_pause_preserves_exact_turn_view_and_timeout() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let mut poker = Poker::new(&mut fixture).await?;
    tokio::time::pause();
    let before = poker.start().await?;
    tokio::time::advance(Duration::from_secs(7)).await;

    poker.handle.pause(&poker.members[0]).await?;

    let requested = poker.snapshot().await?;
    assert_eq!(requested.turn, before.turn);
    assert_eq!(requested.view, before.view);
    assert_eq!(requested.phase, before.phase);
    assert_eq!(requested.revision, before.revision.checked_next()?);
    tokio::time::advance(Duration::from_secs(22)).await;
    assert_eq!(poker.snapshot().await?.turn, before.turn);
    tokio::time::advance(Duration::from_secs(1)).await;
    let pending = poker.settlements.recv().await.ok_or(ActorError::Closed)?;
    assert_eq!(
        pending.outcome().identity().hand_id(),
        support::context(&before)?.hand
    );
    assert_eq!(poker.snapshot().await?.phase, Phase::Settling {});
    drop(pending);
    tokio::time::resume();
    poker.close().await?;
    fixture.close().await
}

#[tokio::test]
async fn requested_pause_becomes_effective_only_after_exact_commit() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let mut poker = Poker::new(&mut fixture).await?;
    poker.start().await?;
    poker.handle.pause(&poker.members[0]).await?;
    poker.act(&poker.snapshot().await?, Action::Fold).await?;
    let request = poker.settlements.recv().await.ok_or(ActorError::Closed)?;
    let pending = poker.snapshot().await?;
    assert_eq!(pending.phase, Phase::Settling {});
    assert!(pending.view.last_result.is_none());

    let identity = request.outcome().identity();
    assert!(request.acknowledge(identity));

    let committed = committed(&poker).await?;
    assert_eq!(committed.phase, Phase::Paused {});
    assert_eq!(committed.revision, pending.revision.checked_next()?);
    assert!(committed.view.last_result.is_some());
    assert!(matches!(
        poker.handle.start(&poker.members[0]).await,
        Err(ActorError::Paused)
    ));
    poker.handle.resume(&poker.members[0]).await?;
    assert_eq!(poker.snapshot().await?.phase, Phase::ResultDisplay {});
    poker.start().await?;
    poker.close().await?;
    fixture.close().await
}

#[tokio::test]
async fn resume_during_pending_settlement_rejects_without_mutation() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let mut poker = Poker::new(&mut fixture).await?;
    let before = poker.start().await?;
    poker.act(&before, Action::Fold).await?;
    let request = poker.settlements.recv().await.ok_or(ActorError::Closed)?;
    poker.handle.pause(&poker.members[0]).await?;
    let pending = poker.snapshot().await?;

    assert!(matches!(
        poker.handle.resume(&poker.members[0]).await,
        Err(ActorError::Settling)
    ));

    let after = poker.snapshot().await?;
    assert_eq!(after.revision, pending.revision);
    assert_eq!(after.phase, Phase::Settling {});
    assert_eq!(after.view, pending.view);
    let identity = request.outcome().identity();
    assert!(request.acknowledge(identity));
    assert_eq!(committed(&poker).await?.phase, Phase::Paused {});
    poker.close().await?;
    fixture.close().await
}

#[tokio::test]
async fn non_admin_and_foreign_controls_leave_state_unchanged() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let poker = Poker::new(&mut fixture).await?;
    let foreign_token = fixture.guest().await?;
    let foreign = fixture
        .registry
        .create(
            fixture.context(&foreign_token),
            rooms::creation("Foreign", 2)?,
        )
        .await?;
    let before = poker.start().await?;

    for member in [&poker.members[1], &foreign.handle] {
        assert!(matches!(
            poker.handle.pause(member).await,
            Err(ActorError::Forbidden)
        ));
        assert!(matches!(
            poker.handle.resume(member).await,
            Err(ActorError::Forbidden)
        ));
    }

    let after = poker.snapshot().await?;
    assert_eq!(after.revision, before.revision);
    assert_eq!(after.turn, before.turn);
    assert_eq!(after.view, before.view);
    poker.close().await?;
    fixture.close().await
}

#[derive(Debug)]
struct AuthClock(AtomicU64);
impl Clock for AuthClock {
    fn now(&self) -> Result<Timestamp, AuthError> {
        Timestamp::new(self.0.load(Ordering::SeqCst))
    }
}

#[tokio::test]
async fn expired_admin_controls_leave_state_unchanged() -> TestResult {
    let clock = Arc::new(AuthClock(AtomicU64::new(1_000_000)));
    let mut fixture = Fixture::with_clock(clock.clone()).await?;
    let poker = Poker::new(&mut fixture).await?;
    let before = poker
        .handle
        .snapshot::<NlheAdapter>(&poker.members[1])
        .await?;
    clock.0.fetch_add(12 * 60 * 60, Ordering::SeqCst);

    assert!(matches!(
        poker.handle.pause(&poker.members[0]).await,
        Err(ActorError::Forbidden)
    ));
    assert!(matches!(
        poker.handle.resume(&poker.members[0]).await,
        Err(ActorError::Forbidden)
    ));

    let after = poker
        .handle
        .snapshot::<NlheAdapter>(&poker.members[1])
        .await?;
    assert_eq!(after.revision, before.revision);
    assert_eq!(after.view, before.view);
    poker.close().await?;
    fixture.close().await
}

async fn committed(
    poker: &Poker,
) -> Result<
    backend::ws::commands::Snapshot<backend::engine::nlhe::view::PlayerView>,
    Box<dyn std::error::Error>,
> {
    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            let snapshot = poker.snapshot().await?;
            if !snapshot.settling {
                return Ok(snapshot);
            }
            tokio::task::yield_now().await;
        }
    })
    .await?
}
