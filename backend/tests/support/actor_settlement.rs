use super::{
    rooms::{Fixture, TestResult},
    support::Poker,
};
use openholdem_backend::{
    engine::{
        ids::HandId,
        nlhe::betting::Action,
        outcome::{OutcomeIdentity, PayloadHash},
    },
    ws::commands::ActorError,
};
use uuid::Uuid;

#[tokio::test]
async fn pending_settlement_services_reads_without_awards_until_exact_receipt() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let mut poker = Poker::new(&mut fixture).await?;
    let before = poker.start().await?;
    poker.act(&before, Action::Fold).await?;
    let request = poker.settlements.recv().await.ok_or(ActorError::Closed)?;
    let pending = poker.snapshot().await?;
    assert!(pending.settling && pending.turn.is_none());
    assert!(pending.view.last_result.is_none());
    for _ in 0..32 {
        let snapshot = poker.snapshot().await?;
        assert_eq!(snapshot.view, pending.view);
        assert_eq!(snapshot.revision, pending.revision);
    }
    assert!(matches!(
        poker.handle.start(&poker.members[0]).await,
        Err(ActorError::Settling)
    ));
    let identity = request.outcome().identity();
    assert!(request.acknowledge(identity));
    for _ in 0..32 {
        let snapshot = poker.snapshot().await?;
        if !snapshot.settling {
            assert!(snapshot.view.last_result.is_some());
            assert_eq!(
                snapshot
                    .view
                    .seats
                    .iter()
                    .map(|seat| seat.stack.value())
                    .sum::<u64>(),
                4000
            );
            assert_eq!(snapshot.revision, pending.revision.checked_next()?);
            poker.close().await?;
            return fixture.close().await;
        }
    }
    poker.close().await?;
    fixture.close().await?;
    drop(fixture);
    Err("ready receipt was not serviced".into())
}

#[tokio::test]
async fn wrong_or_dropped_receipts_leave_pending_outcome_unpublished() -> TestResult {
    for acknowledge in [false, true] {
        let mut fixture = Fixture::new().await?;
        let mut poker = Poker::new(&mut fixture).await?;
        let before = poker.start().await?;
        poker.act(&before, Action::Fold).await?;
        let request = poker.settlements.recv().await.ok_or(ActorError::Closed)?;
        let pending = poker.snapshot().await?;
        if acknowledge {
            assert!(request.acknowledge(OutcomeIdentity::new(
                HandId::from_uuid(Uuid::nil()),
                PayloadHash::from_bytes([0; 32])
            )));
        } else {
            drop(request);
        }
        for _ in 0..8 {
            let snapshot = poker.snapshot().await?;
            assert!(snapshot.settling);
            assert_eq!(snapshot.view, pending.view);
            assert_eq!(snapshot.revision, pending.revision);
        }
        poker.close().await?;
        fixture.close().await?;
        drop(fixture);
    }
    Ok(())
}
