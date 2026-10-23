use super::{
    fake,
    rooms::{Fixture, TestResult},
    support::{self, Poker},
};
use openholdem_backend::{
    engine::{
        nlhe::betting::Action,
        outcome::{OutcomeIdentity, PayloadHash},
    },
    protocol::dto::views::Phase,
    ws::{actor::RoomActor, clock::TokioClock, commands::ActorError},
};
use std::sync::Arc;

#[tokio::test]
async fn resume_during_live_hand_keeps_queued_pause_and_turn() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let poker = Poker::new(&mut fixture).await?;
    poker.start().await?;
    poker.handle.pause(&poker.members[0]).await?;
    let before = poker.snapshot().await?;

    assert!(matches!(
        poker.handle.resume(&poker.members[0]).await,
        Err(ActorError::Engine(_))
    ));

    let after = poker.snapshot().await?;
    assert_eq!(after.revision, before.revision);
    assert_eq!(after.turn, before.turn);
    assert_eq!(after.phase, before.phase);
    assert_eq!(after.view, before.view);
    poker.close().await?;
    fixture.close().await
}

#[tokio::test]
async fn wrong_receipt_never_activates_requested_pause_or_allows_resume() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let mut poker = Poker::new(&mut fixture).await?;
    poker.start().await?;
    poker.handle.pause(&poker.members[0]).await?;
    poker.act(&poker.snapshot().await?, Action::Fold).await?;
    let request = poker.settlements.recv().await.ok_or(ActorError::Closed)?;
    let pending = poker.snapshot().await?;
    let wrong = OutcomeIdentity::new(
        request.outcome().identity().hand_id(),
        PayloadHash::from_bytes([0; 32]),
    );

    assert!(request.acknowledge(wrong));

    tokio::task::yield_now().await;
    assert!(matches!(
        poker.handle.resume(&poker.members[0]).await,
        Err(ActorError::Settling)
    ));
    let after = poker.snapshot().await?;
    assert_eq!(after.phase, Phase::Settling {});
    assert_eq!(after.revision, pending.revision);
    assert_eq!(after.view, pending.view);
    poker.close().await?;
    fixture.close().await
}

#[tokio::test]
async fn generic_game_pause_commits_before_becoming_effective() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let members = support::members(&mut fixture, "GenericAdmin").await?;
    let (actor, handle, mut settlements) =
        RoomActor::attach(&members[0], fake::FakeGame::new, Arc::new(TokioClock))?;
    let task = tokio::spawn(actor.run());
    handle.start(&members[0]).await?;
    handle.pause(&members[0]).await?;
    let live = handle.snapshot::<fake::Adapter>(&members[0]).await?;
    let acting = support::fake_member(&members, &live)?;
    handle
        .action::<fake::Adapter>(acting, (support::context(&live)?, fake::Action::Finish {}))
        .await?;
    let receipt = settlements.recv().await.ok_or(ActorError::Closed)?;
    let identity = receipt.outcome().identity();

    assert!(receipt.acknowledge(identity));

    tokio::task::yield_now().await;
    let after = handle.snapshot::<fake::Adapter>(&members[0]).await?;
    assert_eq!(after.phase, Phase::Paused {});
    assert!(after.view.committed);
    assert!(matches!(
        handle.start(&members[0]).await,
        Err(ActorError::Paused)
    ));
    handle.resume(&members[0]).await?;
    handle.start(&members[0]).await?;
    task.abort();
    assert!(task.await.is_err_and(|error| error.is_cancelled()));
    fixture.close().await
}
