use super::{Case, controls, flow, outcome};
use crate::{
    rooms::{Fixture, TestResult},
    support::Poker,
};
use openholdem_backend::{protocol::dto::views::Phase, ws::commands::ActorError};

pub async fn exercise(case: Case, poker: &mut Poker, fixture: &mut Fixture) -> TestResult {
    match case {
        Case::RepeatedFailure => repeated(poker).await,
        Case::PauseBeforeFailure => paused(poker, true).await,
        Case::PauseDuringFailure => paused(poker, false).await,
        Case::PriorResult => prior_result(poker).await,
        Case::Authorization => controls::authorization(poker, fixture).await,
    }
}

async fn repeated(poker: &mut Poker) -> TestResult {
    let before = poker.snapshot().await?;
    poker.start().await?;
    let first = flow::finish(poker).await?;
    let saved = first.outcome().clone();
    outcome::frozen(poker, &before.view, &saved)?;
    let pending = poker.snapshot().await?;
    assert!(
        pending.view.last_result.is_none(),
        "pending first hand exposed result"
    );
    assert!(
        saved.start().participants().iter().any(|participant| {
            pending.view.seats.iter().any(|seat| {
                seat.player_id == participant.player_id()
                    && seat.stack < participant.starting_stack()
            })
        }),
        "fixture did not distinguish start and pending balances"
    );

    let failed = flow::fail(poker, first).await?;
    outcome::pending(&failed, &pending);
    let retry = flow::retry(poker, &saved).await?;
    let failed_again = flow::fail(poker, retry).await?;
    outcome::pending(&failed_again, &pending);
    let final_retry = flow::retry(poker, &saved).await?;
    let committed = flow::succeed(poker, final_retry, Phase::ResultDisplay {}).await?;

    outcome::committed(&committed, &saved)?;
    let resumed = poker.handle.resume(&poker.members[0]).await?;
    assert!(
        resumed == committed.revision,
        "running postcommit resume mutated state"
    );
    let stable = poker.snapshot().await?;
    assert!(
        stable.view == committed.view,
        "postcommit resume repeated awards"
    );
    assert!(matches!(
        poker.settlements.try_recv(),
        Err(tokio::sync::mpsc::error::TryRecvError::Empty)
    ));
    Ok(())
}

async fn paused(poker: &mut Poker, before_failure: bool) -> TestResult {
    let before = poker.snapshot().await?;
    poker.start().await?;
    if before_failure {
        poker.handle.pause(&poker.members[0]).await?;
    }
    let first = flow::finish(poker).await?;
    let saved = first.outcome().clone();
    outcome::frozen(poker, &before.view, &saved)?;
    flow::fail(poker, first).await?;
    if !before_failure {
        poker.handle.pause(&poker.members[0]).await?;
    }
    let pending = poker.snapshot().await?;

    let retry = flow::retry(poker, &saved).await?;

    assert!(matches!(
        poker.handle.start(&poker.members[0]).await,
        Err(ActorError::Settling)
    ));
    outcome::pending(&poker.snapshot().await?, &pending);
    let committed = flow::succeed(poker, retry, Phase::Paused {}).await?;
    assert!(matches!(
        poker.handle.start(&poker.members[0]).await,
        Err(ActorError::Paused)
    ));
    let still_paused = poker.snapshot().await?;
    assert!(
        still_paused.revision == committed.revision,
        "paused start changed revision"
    );
    assert!(
        still_paused.view == committed.view,
        "paused start changed committed result"
    );
    let resumed = poker.handle.resume(&poker.members[0]).await?;
    assert!(
        resumed == committed.revision.checked_next()?,
        "postcommit unpause revision mismatch"
    );
    let unpaused = poker.snapshot().await?;
    assert_eq!(unpaused.phase, Phase::ResultDisplay {});
    assert!(
        unpaused.view == committed.view,
        "unpause changed accounting"
    );
    let next = poker.start().await?;
    assert!(
        next.turn.is_some(),
        "postcommit unpause did not permit hand"
    );
    assert!(
        next.view.hand_id != committed.view.hand_id,
        "next hand reused identity"
    );
    Ok(())
}

async fn prior_result(poker: &mut Poker) -> TestResult {
    poker.start().await?;
    let first = flow::finish(poker).await?;
    let committed = flow::succeed(poker, first, Phase::ResultDisplay {}).await?;
    let prior = committed
        .view
        .last_result
        .clone()
        .ok_or(ActorError::Invariant)?;
    let second_live = poker.start().await?;
    assert!(
        second_live.view.last_result.as_ref() == Some(&prior),
        "new hand lost previous result"
    );
    let second = flow::finish(poker).await?;
    let saved = second.outcome().clone();
    outcome::frozen(poker, &committed.view, &saved)?;
    assert!(
        saved.identity().hand_id() != prior.hand_id,
        "second outcome reused first identity"
    );

    let failed = flow::fail(poker, second).await?;
    assert!(
        failed.view.last_result.as_ref() == Some(&prior),
        "failure replaced acknowledged result"
    );
    let retry = flow::retry(poker, &saved).await?;
    let pending = poker.snapshot().await?;
    assert!(
        pending.view.last_result.as_ref() == Some(&prior),
        "retry replaced acknowledged result"
    );
    let second_commit = flow::succeed(poker, retry, Phase::ResultDisplay {}).await?;

    let result = second_commit
        .view
        .last_result
        .as_ref()
        .ok_or(ActorError::Invariant)?;
    assert!(
        result != &prior,
        "second success retained previous hand result"
    );
    assert!(
        result.hand_id == saved.identity().hand_id(),
        "second success committed wrong hand"
    );
    outcome::committed(&second_commit, &saved)
}
