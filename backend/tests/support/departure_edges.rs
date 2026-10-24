use super::{
    rooms::{self, Fixture, TestResult},
    support::Table,
};
use openholdem_backend::{
    auth::{AuthError, Clock, Timestamp},
    engine::errors::EngineError,
    ws::{commands::ActorError, nlhe::NlheAdapter},
};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

#[tokio::test]
async fn foreign_repeated_and_final_member_departure_reject_without_mutation() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let table = Table::new(&mut fixture, 1, 2).await?;
    let token = fixture.guest().await?;
    let request = rooms::creation("Foreign", 2)?;
    let foreign = fixture
        .registry
        .create(fixture.context(&token), request)
        .await?
        .handle;
    let before = table
        .handle
        .snapshot::<NlheAdapter>(table.member(0)?)
        .await?;

    assert!(matches!(
        table.handle.depart_between_hands(&foreign).await,
        Err(ActorError::Forbidden)
    ));

    let after = table
        .handle
        .snapshot::<NlheAdapter>(table.member(0)?)
        .await?;
    assert_eq!(before.revision, after.revision);
    assert_eq!(before.view, after.view);
    table.handle.depart_between_hands(table.member(1)?).await?;
    let before = table
        .handle
        .snapshot::<NlheAdapter>(table.member(0)?)
        .await?;
    assert!(matches!(
        table.handle.depart_between_hands(table.member(1)?).await,
        Err(ActorError::Forbidden)
    ));
    assert!(matches!(
        table.handle.depart_between_hands(table.member(0)?).await,
        Err(ActorError::WouldOrphanRoom)
    ));
    let after = table
        .handle
        .snapshot::<NlheAdapter>(table.member(0)?)
        .await?;
    assert_eq!(before.revision, after.revision);
    assert_eq!(before.view, after.view);
    assert!(table.member(0)?.seat()?.admin);
    assert!(matches!(
        fixture
            .service
            .reserve_seat(table.token(0)?.clone(), foreign.identity().room_id)
            .await,
        Err(AuthError::Seated)
    ));
    table.close().await?;
    fixture.close().await
}

#[tokio::test]
async fn playing_and_pending_departure_preserve_turn_and_frozen_outcome() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let mut table = Table::new(&mut fixture, 2, 3).await?;
    table.handle.start(table.member(0)?).await?;
    table.handle.pause(table.member(0)?).await?;
    let before = table
        .handle
        .snapshot::<NlheAdapter>(table.member(0)?)
        .await?;

    assert!(matches!(
        table.handle.depart_between_hands(table.member(0)?).await,
        Err(ActorError::Engine(EngineError::HandInProgress))
    ));

    let after = table
        .handle
        .snapshot::<NlheAdapter>(table.member(0)?)
        .await?;
    assert_eq!(before.revision, after.revision);
    assert_eq!(before.turn, after.turn);
    assert_eq!(before.view, after.view);
    table.fold().await?;
    table.fold().await?;
    let request = table.settlements.recv().await.ok_or("pending")?;
    let frozen = request.outcome().clone();
    let before = table
        .handle
        .snapshot::<NlheAdapter>(table.member(0)?)
        .await?;
    assert!(matches!(
        table.handle.depart_between_hands(table.member(1)?).await,
        Err(ActorError::Settling)
    ));
    let after = table
        .handle
        .snapshot::<NlheAdapter>(table.member(0)?)
        .await?;
    assert_eq!(before.revision, after.revision);
    assert_eq!(before.view, after.view);
    assert_eq!(request.outcome(), &frozen);
    drop(request);
    table.close().await?;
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
async fn expired_departure_rejects_without_releasing_the_seat() -> TestResult {
    let clock = Arc::new(AuthClock(AtomicU64::new(1_000_000)));
    let mut fixture = Fixture::with_clock(clock.clone()).await?;
    let table = Table::new(&mut fixture, 2, 2).await?;
    clock.0.fetch_add(24 * 60 * 60, Ordering::SeqCst);

    assert!(matches!(
        table.handle.depart_between_hands(table.member(0)?).await,
        Err(ActorError::Forbidden)
    ));

    clock.0.store(1_000_000, Ordering::SeqCst);
    let after = table
        .handle
        .snapshot::<NlheAdapter>(table.member(0)?)
        .await?;
    assert_eq!(after.revision.value(), 0);
    assert_eq!(after.view.seats.len(), 2);
    assert_eq!(table.member(0)?.occupancy()?.0, 2);
    table.close().await?;
    fixture.close().await
}
