use super::{
    fake,
    rooms::{self, Fixture, TestResult},
    support,
};
use openholdem_backend::{
    auth::AuthError,
    ws::{actor::RoomActor, clock::TokioClock, commands::ActorError, nlhe::NlheAdapter},
};
use std::{
    future::Future,
    sync::Arc,
    task::{Context, Poll, Waker},
};

#[tokio::test]
async fn bounded_mailbox_retains_accepted_work_after_reply_cancellation() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let members = support::members(&mut fixture, "QueueOwner").await?;
    let (actor, handle, _settlements) =
        RoomActor::attach(&members[0], fake::FakeGame::new, Arc::new(TokioClock))?;
    assert!(RoomActor::attach(&members[0], fake::FakeGame::new, Arc::new(TokioClock)).is_err());
    let mut start = Box::pin(handle.start(&members[0]));
    assert!(
        start
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
            .is_pending()
    );
    drop(start);
    for _ in 0..255 {
        let mut snapshot = Box::pin(handle.snapshot::<fake::Adapter>(&members[0]));
        assert!(
            snapshot
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
        );
    }
    assert!(matches!(
        handle.snapshot::<fake::Adapter>(&members[0]).await,
        Err(ActorError::Busy)
    ));
    let task = tokio::spawn(actor.run());
    tokio::task::yield_now().await;
    let before = handle.snapshot::<fake::Adapter>(&members[0]).await?;
    assert!(before.turn.is_some());
    let member = support::fake_member(&members, &before)?;
    for _ in 0..3 {
        let mut action =
            Box::pin(handle.action::<fake::Adapter>(
                member,
                (support::context(&before)?, fake::Action::Step {}),
            ));
        assert!(
            action
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
        );
    }
    let after = handle.snapshot::<fake::Adapter>(member).await?;
    assert_eq!(after.view.steps, 1);
    assert_eq!(after.revision, before.revision.checked_next()?);
    task.abort();
    assert!(task.await.is_err_and(|error| error.is_cancelled()));
    assert!(matches!(
        handle.snapshot::<fake::Adapter>(member).await,
        Err(ActorError::Closed)
    ));
    assert!(member.seat().is_err());
    fixture.close().await
}

#[tokio::test]
async fn actor_admission_preserves_frozen_hand_and_releases_leases_on_abort() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let poker = support::Poker::new(&mut fixture).await?;
    let before = poker.start().await?;
    let guest = fixture.guest().await?;
    let identity = poker.members[0].identity();
    let (left, right) = tokio::join!(
        fixture
            .registry
            .join(fixture.context(&guest), rooms::join(identity)),
        fixture
            .registry
            .join(fixture.context(&guest), rooms::join(identity))
    );
    let (left, right) = (left?, right?);
    assert_ne!(left.granted, right.granted);
    assert_eq!(left.handle.occupancy()?.0, 3);
    let joined = poker.handle.snapshot::<NlheAdapter>(&left.handle).await?;
    assert_eq!(joined.turn, before.turn);
    assert!(joined.view.own_cards.is_empty() && joined.view.legal_actions.is_none());
    drop(left);
    drop(right);
    assert!(matches!(
        fixture.service.mutate(rooms::logout(&guest)?).await,
        Err(AuthError::Seated)
    ));
    poker.close().await?;
    assert!(
        fixture
            .registry
            .join(fixture.context(&guest), rooms::join(before.room))
            .await
            .is_err()
    );
    fixture.service.mutate(rooms::logout(&guest)?).await?;
    fixture.close().await
}

#[tokio::test]
async fn dropped_unrun_actor_releases_queued_requests_and_members() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let members = support::members(&mut fixture, "DroppedOwner").await?;
    let (actor, handle, _settlements) =
        RoomActor::attach(&members[0], fake::FakeGame::new, Arc::new(TokioClock))?;
    let mut snapshot = Box::pin(handle.snapshot::<fake::Adapter>(&members[0]));
    assert!(
        snapshot
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
            .is_pending()
    );
    drop(actor);
    assert!(matches!(
        snapshot
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop())),
        Poll::Ready(Err(ActorError::Closed))
    ));
    assert!(members[0].seat().is_err());
    fixture.close().await
}

#[tokio::test]
async fn cancelled_queued_join_keeps_one_grant_until_actor_is_dropped() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let members = support::members(&mut fixture, "JoinOwner").await?;
    let (actor, handle, _settlements) =
        RoomActor::attach(&members[0], fake::FakeGame::new, Arc::new(TokioClock))?;
    let guest = fixture.guest().await?;
    let mut join = Box::pin(
        fixture
            .registry
            .join(fixture.context(&guest), rooms::join(members[0].identity())),
    );
    for _ in 0..3 {
        assert!(
            join.as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
        );
        fixture.service.authenticate(guest.clone()).await?;
    }
    drop(join);
    assert!(matches!(
        fixture.service.mutate(rooms::logout(&guest)?).await,
        Err(AuthError::Seated)
    ));
    let task = tokio::spawn(actor.run());
    let rejoined = fixture
        .registry
        .join(fixture.context(&guest), rooms::join(members[0].identity()))
        .await?;
    assert!(!rejoined.granted);
    assert_eq!(rejoined.handle.occupancy()?.0, 3);
    assert_eq!(rejoined.handle.seat()?.stack.value(), 2000);
    fixture.runtime.shutdown().await?;
    assert!(matches!(
        handle.snapshot::<fake::Adapter>(&members[0]).await,
        Err(ActorError::Forbidden)
    ));
    task.abort();
    assert!(task.await.is_err_and(|error| error.is_cancelled()));
    fixture.database.pool().close().await;
    drop(fixture);
    Ok(())
}
