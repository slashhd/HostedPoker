use super::{
    backend, fake,
    rooms::{self, Fixture, TestResult},
};
use backend::ws::{
    PreparedSettings,
    actor::RoomActor,
    clock::TokioClock,
    commands::ActorError,
    settings::{RoomSettings, RoomSettingsInput},
};
use std::{
    future::Future,
    sync::{Arc, Weak},
    task::{Context, Waker},
};

fn candidate(
    name: &str,
) -> Result<(PreparedSettings<fake::FakeGame>, Weak<()>), Box<dyn std::error::Error>> {
    let resource = Arc::new(());
    let weak = Arc::downgrade(&resource);
    Ok((
        PreparedSettings::new(
            RoomSettings::parse(RoomSettingsInput::defaults(name)?)?,
            move |settings, grants| {
                drop(resource);
                fake::FakeGame::new(settings, grants)
            },
        ),
        weak,
    ))
}

#[tokio::test]
async fn unsent_full_closed_and_queued_actor_drop_release_candidate_resources() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let token = fixture.guest().await?;
    let owner = fixture
        .registry
        .create(fixture.context(&token), rooms::creation("Old", 6)?)
        .await?
        .handle;
    let (actor, handle, _settlements) =
        RoomActor::attach(&owner, fake::FakeGame::new, Arc::new(TokioClock))?;
    let (prepared, unsent) = candidate("Unsent")?;
    drop(handle.replace_settings(&owner, prepared));
    assert!(unsent.upgrade().is_none());
    let (prepared, queued) = candidate("Queued")?;
    let mut request = Box::pin(handle.replace_settings(&owner, prepared));
    assert!(
        request
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
            .is_pending()
    );
    drop(request);
    assert!(queued.upgrade().is_some());
    for _ in 0..255 {
        let mut read = Box::pin(handle.check_settings(&owner));
        assert!(
            read.as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
        );
    }
    let (prepared, full) = candidate("Full")?;

    assert!(matches!(
        handle.replace_settings(&owner, prepared).await,
        Err(ActorError::Busy)
    ));

    assert!(full.upgrade().is_none());
    drop(actor);
    assert!(queued.upgrade().is_none());
    let (prepared, closed) = candidate("Closed")?;
    assert!(matches!(
        handle.replace_settings(&owner, prepared).await,
        Err(ActorError::Closed)
    ));
    assert!(closed.upgrade().is_none());
    fixture.close().await
}

#[tokio::test]
async fn cancelled_replies_keep_two_complete_replacements_in_mailbox_order() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let token = fixture.guest().await?;
    let owner = fixture
        .registry
        .create(fixture.context(&token), rooms::creation("Old", 6)?)
        .await?
        .handle;
    let (actor, handle, _settlements) =
        RoomActor::attach(&owner, fake::FakeGame::new, Arc::new(TokioClock))?;
    for (name, stack, timer, visuals) in [("First", 3000, 15, true), ("Second", 5000, 60, false)] {
        let mut input = RoomSettingsInput::defaults(name)?;
        input.bounds.starting = backend::engine::money::ChipAmount::new(stack)?;
        input.timer_seconds = timer;
        input.visuals = visuals;
        let mut request = Box::pin(handle.replace_settings(
            &owner,
            PreparedSettings::new(RoomSettings::parse(input)?, fake::FakeGame::new),
        ));
        assert!(
            request
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
                .is_pending()
        );
    }

    let task = tokio::spawn(actor.run());

    let snapshot = handle.snapshot::<fake::Adapter>(&owner).await?;
    assert_eq!(snapshot.revision.value(), 2);
    assert_eq!(owner.settings()?.name(), "Second");
    assert_eq!(owner.settings()?.timer_seconds(), 60);
    assert_eq!(owner.seat()?.stack.value(), 5000);
    assert!(owner.seat()?.inventory.is_none());
    assert_eq!(owner.occupancy()?.1.value(), 5000);
    task.abort();
    assert!(task.await.is_err_and(|error| error.is_cancelled()));
    fixture.close().await
}
