use super::{
    CUSTOM, custom,
    fixture::{Fixture, Result, creation, join},
};
use openholdem_backend::{
    chip_service::{ChipServiceError, with_custom_solver},
    engine::{
        chips::{ChipError, Denominations},
        money::ChipAmount,
    },
    ws::{
        admission::AdmissionError,
        commands::ActorError,
        nlhe::NlheAdapter,
        runtime::{CreatedRoom, RuntimeError},
    },
};
use std::time::Duration;

#[tokio::test(flavor = "current_thread")]
async fn busy_worker_preflight_and_cancelled_preparation_leave_the_room_unchanged() -> Result {
    let _serial = CUSTOM.lock().await;
    let mut fixture = Fixture::new().await?;
    let token = fixture.guest().await?;
    let created = fixture
        .rooms
        .create(fixture.context(&token), creation("Worker unchanged")?)
        .await?;
    let (started_tx, started_rx) = tokio::sync::oneshot::channel();
    let (release_tx, release_rx) = std::sync::mpsc::sync_channel(1);
    let (finished_tx, finished_rx) = tokio::sync::oneshot::channel();
    let job = tokio::spawn(with_custom_solver(
        Denominations::new(&[1, 3, 4])?,
        move |table| {
            started_tx
                .send(std::thread::current().id())
                .map_err(|_| ChipError::SolverInvariant)?;
            release_rx.recv().map_err(|_| ChipError::SolverInvariant)?;
            let counts = table.counts(ChipAmount::new(6)?)?;
            finished_tx
                .send(counts)
                .map_err(|_| ChipError::SolverInvariant)
        },
    ));
    let thread = tokio::time::timeout(Duration::from_secs(10), started_rx).await??;
    assert_ne!(thread, std::thread::current().id());
    let result = tokio::time::timeout(
        Duration::from_secs(10),
        held_worker_denials(&mut fixture, &created),
    )
    .await;
    release_tx.send(())?;
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(10), finished_rx).await??,
        [0, 2, 0]
    );
    job.await??;
    fixture.close().await?;
    drop(fixture);
    result?
}

async fn held_worker_denials(fixture: &mut Fixture, created: &CreatedRoom) -> Result {
    let member = &created.admission.handle;
    let initial = created.actor.snapshot::<NlheAdapter>(member).await?;
    let settings = custom(6, false)?;

    let denied = fixture
        .rooms
        .update_settings(&created.actor, member, settings)
        .await;

    assert!(matches!(
        denied,
        Err(RuntimeError::Admission(AdmissionError::Solver(
            ChipServiceError::Busy
        )))
    ));
    let after = created.actor.snapshot::<NlheAdapter>(member).await?;
    assert_eq!(after.revision, initial.revision);
    assert_eq!(after.view, initial.view);
    assert_eq!(member.settings()?.name(), "Worker unchanged");
    let settings = custom(4, true)?;
    {
        let mut update = Box::pin(
            fixture
                .rooms
                .update_settings(&created.actor, member, settings),
        );
        std::future::poll_fn(|context| {
            assert!(update.as_mut().poll(context).is_pending());
            std::task::Poll::Ready(())
        })
        .await;
    }
    let cancelled = created.actor.snapshot::<NlheAdapter>(member).await?;
    assert_eq!(cancelled.revision, initial.revision);
    assert_eq!(cancelled.view, initial.view);
    let automatic = creation("Cheap automatic")?.settings;
    let revision = fixture
        .rooms
        .update_settings(&created.actor, member, automatic)
        .await?;
    assert_eq!(revision.value(), 1);
    let guest = fixture.guest().await?;
    let joined = fixture
        .rooms
        .join(fixture.context(&guest), join(member.identity()))
        .await?;
    let before = created.actor.snapshot::<NlheAdapter>(member).await?;
    for (requester, admin) in [(&joined.handle, false), (member, true)] {
        let settings = custom(4, true)?;
        let result = fixture
            .rooms
            .update_settings(&created.actor, requester, settings)
            .await;
        match (admin, result) {
            (true, Err(RuntimeError::Actor(ActorError::Engine(_))))
            | (false, Err(RuntimeError::Actor(ActorError::Forbidden))) => {}
            (_, result) => return Err(format!("unexpected preflight result: {result:?}").into()),
        }
        let after = created.actor.snapshot::<NlheAdapter>(member).await?;
        assert_eq!(after.revision, before.revision);
        assert_eq!(after.view, before.view);
        assert_eq!(member.settings()?.name(), "Cheap automatic");
    }
    Ok(())
}
