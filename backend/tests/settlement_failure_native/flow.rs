use super::outcome;
use crate::{
    rooms::TestResult,
    support::{self, Poker},
};
use openholdem_backend::{
    engine::{
        nlhe::{betting::Action, view::PlayerView},
        outcome::PendingOutcome,
    },
    protocol::dto::views::Phase,
    ws::{
        commands::{ActorError, Snapshot},
        nlhe::NlheAdapter,
        settlement_port::SettlementRequest,
    },
};
use std::time::Duration;

pub type NativeSnapshot = Snapshot<PlayerView>;

pub async fn phase(
    poker: &Poker,
    expected: Phase,
) -> Result<NativeSnapshot, Box<dyn std::error::Error>> {
    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            let snapshot = poker.snapshot().await?;
            if snapshot.phase == expected {
                return Ok(snapshot);
            }
            tokio::task::yield_now().await;
        }
    })
    .await?
}

pub async fn request(poker: &mut Poker) -> Result<SettlementRequest, Box<dyn std::error::Error>> {
    Ok(
        tokio::time::timeout(Duration::from_secs(2), poker.settlements.recv())
            .await?
            .ok_or(ActorError::Closed)?,
    )
}

pub async fn finish(poker: &mut Poker) -> Result<SettlementRequest, Box<dyn std::error::Error>> {
    let snapshot = poker.snapshot().await?;
    let acting = support::fake_member(&poker.members, &snapshot)?;
    let recipient = poker.handle.snapshot::<NlheAdapter>(acting).await?;
    poker.act(&recipient, Action::Fold).await?;
    request(poker).await
}

pub async fn fail(
    poker: &Poker,
    request: SettlementRequest,
) -> Result<NativeSnapshot, Box<dyn std::error::Error>> {
    let before = both_pending(poker).await?;
    assert!(request.fail(), "fixture failure report was not delivered");
    let failed = phase(poker, Phase::PersistenceFailed {}).await?;
    for (actual, saved) in both_pending(poker).await?.iter().zip(&before) {
        assert_eq!(actual.phase, Phase::PersistenceFailed {});
        assert!(
            actual.revision == saved.revision.checked_next()?,
            "failure revision not incremented once"
        );
        outcome::pending(actual, saved);
    }
    Ok(failed)
}

pub async fn retry(
    poker: &mut Poker,
    saved: &PendingOutcome,
) -> Result<SettlementRequest, Box<dyn std::error::Error>> {
    let failed = phase(poker, Phase::PersistenceFailed {}).await?;
    let before = both_pending(poker).await?;
    let accepted = poker.handle.resume(&poker.members[0]).await?;
    assert!(
        accepted == failed.revision.checked_next()?,
        "retry revision not incremented once"
    );
    let retry = request(poker).await?;
    outcome::identical(retry.outcome(), saved);
    let inflight = poker.snapshot().await?;
    assert_eq!(inflight.phase, Phase::Settling {});
    assert!(
        inflight.revision == accepted,
        "retry has unexpected revision"
    );
    outcome::pending(&inflight, &failed);
    for (actual, previous) in both_pending(poker).await?.iter().zip(&before) {
        assert_eq!(actual.phase, Phase::Settling {});
        assert!(
            actual.revision == accepted,
            "recipient retry revision mismatch"
        );
        outcome::pending(actual, previous);
    }
    assert!(matches!(
        poker.handle.resume(&poker.members[0]).await,
        Err(ActorError::Settling)
    ));
    let duplicate = poker.snapshot().await?;
    assert!(
        duplicate.revision == accepted,
        "duplicate resume changed revision"
    );
    outcome::pending(&duplicate, &inflight);
    assert!(
        matches!(
            poker.settlements.try_recv(),
            Err(tokio::sync::mpsc::error::TryRecvError::Empty)
        ),
        "duplicate resume queued work"
    );
    Ok(retry)
}

pub async fn succeed(
    poker: &mut Poker,
    request: SettlementRequest,
    expected: Phase,
) -> Result<NativeSnapshot, Box<dyn std::error::Error>> {
    let saved = request.outcome().clone();
    let before = poker.snapshot().await?;
    assert!(
        request.acknowledge(saved.identity()),
        "fixture success report was not delivered"
    );
    let committed = phase(poker, expected).await?;
    assert!(
        committed.revision == before.revision.checked_next()?,
        "commit revision not incremented once"
    );
    outcome::committed(&committed, &saved)?;
    let stable = poker.snapshot().await?;
    assert!(stable.revision == committed.revision, "commit repeated");
    assert!(
        stable.view == committed.view,
        "committed result changed without command"
    );
    assert!(
        matches!(
            poker.settlements.try_recv(),
            Err(tokio::sync::mpsc::error::TryRecvError::Empty)
        ),
        "success queued another hand"
    );
    Ok(committed)
}

pub async fn both_pending(
    poker: &Poker,
) -> Result<[NativeSnapshot; 2], Box<dyn std::error::Error>> {
    Ok([
        poker
            .handle
            .snapshot::<NlheAdapter>(&poker.members[0])
            .await?,
        poker
            .handle
            .snapshot::<NlheAdapter>(&poker.members[1])
            .await?,
    ])
}

pub async fn unchanged(poker: &Poker, before: &[NativeSnapshot; 2]) -> TestResult {
    for (actual, saved) in both_pending(poker).await?.iter().zip(before) {
        outcome::pending(actual, saved);
        assert!(
            actual.revision == saved.revision,
            "rejected control changed revision"
        );
        assert_eq!(actual.phase, saved.phase);
    }
    Ok(())
}
