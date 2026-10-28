use super::{flow, outcome};
use crate::{
    rooms::{self, Fixture, TestResult},
    support::Poker,
};
use openholdem_backend::{
    protocol::dto::views::Phase,
    ws::{PreparedSettings, commands::ActorError, nlhe::NlheGame},
};

pub async fn authorization(poker: &mut Poker, fixture: &mut Fixture) -> TestResult {
    let token = fixture.guest().await?;
    let creation = rooms::creation("Foreign native retry", 2)?;
    let foreign = fixture
        .registry
        .create(fixture.context(&token), creation)
        .await?;
    let before_start = poker.snapshot().await?;
    poker.start().await?;
    let first = flow::finish(poker).await?;
    let saved = first.outcome().clone();
    outcome::frozen(poker, &before_start.view, &saved)?;
    flow::fail(poker, first).await?;
    let before = flow::both_pending(poker).await?;

    for member in [&poker.members[1], &foreign.handle] {
        assert!(matches!(
            poker.handle.resume(member).await,
            Err(ActorError::Forbidden)
        ));
        flow::unchanged(poker, &before).await?;
        assert!(
            matches!(
                poker.settlements.try_recv(),
                Err(tokio::sync::mpsc::error::TryRecvError::Empty)
            ),
            "unauthorized resume queued storage"
        );
    }
    pending_controls(poker).await?;
    flow::unchanged(poker, &before).await?;
    let retry = flow::retry(poker, &saved).await?;
    let inflight = flow::both_pending(poker).await?;
    pending_controls(poker).await?;
    flow::unchanged(poker, &inflight).await?;
    flow::succeed(poker, retry, Phase::ResultDisplay {}).await?;
    Ok(())
}

async fn pending_controls(poker: &mut Poker) -> TestResult {
    let [owner, guest] = &poker.members;
    assert!(matches!(
        poker.handle.start(owner).await,
        Err(ActorError::Settling)
    ));
    assert!(matches!(
        poker.handle.check_settings(owner).await,
        Err(ActorError::Settling)
    ));
    let prepared = PreparedSettings::new(owner.settings()?, |settings, grants| {
        NlheGame::new(settings, grants, None)
    });
    assert!(matches!(
        poker.handle.replace_settings(owner, prepared).await,
        Err(ActorError::Settling)
    ));
    for member in [owner, guest] {
        assert!(matches!(
            poker.handle.depart_between_hands(member).await,
            Err(ActorError::Settling)
        ));
        assert!(
            member.seat().is_ok(),
            "pending departure released membership"
        );
    }
    assert!(
        matches!(
            poker.settlements.try_recv(),
            Err(tokio::sync::mpsc::error::TryRecvError::Empty)
        ),
        "pending control queued storage"
    );
    Ok(())
}
