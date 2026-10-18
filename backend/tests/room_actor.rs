//! Serialized room ownership and authoritative monotonic deadlines.

#[path = "support/actor_boundaries.rs"]
mod boundaries;
#[path = "support/database.rs"]
mod database;
#[path = "support/actor_fake.rs"]
mod fake;
#[path = "support/actor_mailbox.rs"]
mod mailbox;
#[path = "support/rooms.rs"]
mod rooms;
#[path = "support/actor_settlement.rs"]
mod settlement;
#[path = "support/actor_fixture.rs"]
mod support;

use openholdem_backend as backend;

use openholdem_backend::{
    engine::nlhe::betting::Action,
    ws::{actor::RoomActor, clock::TokioClock, commands::ActorError, nlhe::NlheAdapter},
};
use rooms::{Fixture, TestResult};
use std::{sync::Arc, time::Duration};
use support::{Poker, context, fake_member};

#[tokio::test]
async fn monotonic_turns_and_generic_engine_are_serialized() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let poker = Poker::new(&mut fixture).await?;
    tokio::time::pause();
    let initial = poker.start().await?;
    let first = initial.turn.ok_or(ActorError::Stale)?;
    tokio::time::advance(Duration::from_secs(29)).await;
    let early = poker.snapshot().await?;
    assert_eq!(early.revision, initial.revision);
    poker.act(&early, Action::Call).await?;
    let second = poker.snapshot().await?;
    assert_ne!(second.turn.ok_or(ActorError::Stale)?.id, first.id);
    assert_eq!(poker.members[0].seat()?.stack.value(), 1980);
    let own = poker
        .handle
        .snapshot::<NlheAdapter>(&poker.members[1])
        .await?;
    assert_eq!(own.view.own_cards.len(), 2);
    assert_ne!(own.view.own_cards, initial.view.own_cards);
    tokio::time::advance(Duration::from_secs(30)).await;
    assert!(poker.act(&second, Action::Check).await.is_err());
    let timeout = poker.snapshot().await?;
    assert_eq!(timeout.view.board.len(), 3);
    assert_eq!(timeout.revision.value(), second.revision.value() + 1);
    tokio::time::resume();
    poker.close().await?;

    let members = support::members(&mut fixture, "FakeOwner").await?;
    let (actor, handle, mut settlements) =
        RoomActor::attach(&members[0], fake::FakeGame::new, Arc::new(TokioClock))?;
    let task = tokio::spawn(actor.run());
    handle.start(&members[0]).await?;
    let before = handle.snapshot::<fake::Adapter>(&members[0]).await?;
    let member = fake_member(&members, &before)?;
    handle
        .action::<fake::Adapter>(member, (context(&before)?, fake::Action::Step {}))
        .await?;
    let after = handle.snapshot::<fake::Adapter>(member).await?;
    assert_eq!(after.view.steps, 1);
    assert_ne!(before.turn, after.turn);
    handle
        .action::<fake::Adapter>(member, (context(&after)?, fake::Action::Finish {}))
        .await?;
    let pending = settlements.recv().await.ok_or(ActorError::Closed)?;
    let snapshot = handle.snapshot::<fake::Adapter>(member).await?;
    assert!(snapshot.settling && !snapshot.view.committed);
    assert!(matches!(
        handle.start(&members[0]).await,
        Err(ActorError::Settling)
    ));
    let identity = pending.outcome().identity();
    assert!(pending.acknowledge(identity));
    tokio::task::yield_now().await;
    let committed = handle.snapshot::<fake::Adapter>(member).await?;
    assert!(!committed.settling && committed.view.committed);
    handle.start(&members[0]).await?;
    let next = handle.snapshot::<fake::Adapter>(member).await?;
    assert_ne!(
        next.turn.ok_or(ActorError::Stale)?.hand,
        before.turn.ok_or(ActorError::Stale)?.hand
    );
    task.abort();
    assert!(task.await.is_err_and(|error| error.is_cancelled()));
    fixture.close().await
}

#[tokio::test]
async fn stale_timer_races_and_forged_system_commands_do_not_mutate() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let poker = Poker::new(&mut fixture).await?;
    tokio::time::pause();
    let before = poker.start().await?;
    for body in [
        r#"{"type":"timeout"}"#,
        r#"{"type":"storage","success":true}"#,
        r#"{"type":"step","playerId":"forged"}"#,
    ] {
        assert!(serde_json::from_str::<fake::Action>(body).is_err());
    }
    poker.act(&before, Action::Call).await?;
    assert!(matches!(
        poker.act(&before, Action::AllIn).await,
        Err(ActorError::Stale)
    ));
    let after = poker.snapshot().await?;
    tokio::time::advance(Duration::from_secs(30)).await;
    let (left, right) = tokio::join!(
        poker.act(&after, Action::AllIn),
        poker.act(&after, Action::Check)
    );
    assert!(left.is_err() && right.is_err());
    let observed = poker.snapshot().await?;
    assert_eq!(observed.revision.value(), after.revision.value() + 1);
    assert_eq!(observed.view.board.len(), 3);
    assert_eq!(
        observed
            .view
            .seats
            .iter()
            .map(|seat| seat.stack.value())
            .sum::<u64>(),
        3960
    );
    tokio::time::resume();
    poker.close().await?;
    fixture.close().await
}
