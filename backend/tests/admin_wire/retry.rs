use super::{Result, Scenario, lifecycle, observe, scenario::Flow};
use crate::wire::{self, require};
use openholdem_backend::{
    engine::outcome::PendingOutcome,
    protocol::{
        dto::views::{Phase, RoomSnapshot, SettlementStatus},
        errors::ProtocolError,
        events::ChangeKind,
    },
    ws::settlement_port::SettlementRequest,
};

pub async fn run(flow: &mut Flow<'_>, scenario: Scenario) -> Result {
    if matches!(scenario, Scenario::RetryPause) {
        flow.change("start").await?;
        flow.pending().await?;
        let prior = flow.request().await?;
        let identity = prior.outcome().identity();
        require(prior.acknowledge(identity), "prior committed fixture hand")?;
        observe::update(flow.subscriber, ChangeKind::HandCompleted).await?;
    }
    let started = flow.change("start").await?;
    let requested = flow.change("pause").await?;
    observe::preserved(&started, &requested)?;
    let mut pending = flow.pending().await?;
    let original = flow.request().await?;
    let saved = original.outcome().clone();
    flow.denied("resume", ProtocolError::SettlementPending {})
        .await?;
    if matches!(scenario, Scenario::RetryCloseBefore) {
        let closing = flow.change("close").await?;
        observe::preserved(&pending, &closing)?;
        pending = closing;
        flow.denied("resume", ProtocolError::RoomUnavailable {})
            .await?;
    }
    require(original.fail(), "explicit original failure delivered")?;
    let mut failed = observe::update(flow.subscriber, ChangeKind::StateChanged).await?;
    failed_state(&pending, &failed)?;
    if matches!(scenario, Scenario::RetryCloseAfter) {
        let closing = flow.change("close").await?;
        observe::preserved(&failed, &closing)?;
        failed = closing;
    }
    observe::refill().await;
    let room = flow.room()?;
    wire::command(flow.subscriber, room, "resume").await?;
    observe::ack(
        flow.subscriber,
        failed.revision.0,
        Some(ProtocolError::Forbidden {}),
    )
    .await?;
    flow.empty()?;
    let (request, resumed) = retry(flow, (&saved, &failed)).await?;
    duplicate(flow, scenario).await?;
    require(request.fail(), "second explicit failure")?;
    let again = observe::update(flow.subscriber, ChangeKind::StateChanged).await?;
    failed_state(&resumed, &again)?;
    let (exact, _) = retry(flow, (&saved, &again)).await?;
    duplicate(flow, scenario).await?;
    let before_commit = flow.native().await?;
    require(
        exact.acknowledge(saved.identity()),
        "exact owned receipt delivered once, not DB durability",
    )?;
    let completed = observe::update(flow.subscriber, ChangeKind::HandCompleted).await?;
    require(
        completed.phase == Phase::Paused {}
            && completed.revision.0 == before_commit.revision.checked_next()?
            && completed.settlement
                == SettlementStatus::Committed {
                    hand_id: saved.identity().hand_id().into(),
                }
            && completed
                .last_result
                .as_ref()
                .is_some_and(|result| result.hand_id.0 == saved.identity().hand_id()),
        "one exact completion retains pause and publishes only matching result",
    )?;
    finish(flow, (scenario, completed)).await
}

fn failed_state(before: &RoomSnapshot, failed: &RoomSnapshot) -> Result {
    require(
        failed.phase == Phase::PersistenceFailed {}
            && failed.revision.0 == before.revision.0.checked_next()?
            && failed.settlement
                == SettlementStatus::Failed {
                    hand_id: failed.hand_id.ok_or("failed hand")?,
                },
        "failure advances exactly one revision with paired failed status",
    )?;
    observe::preserved(before, failed)
}

async fn retry(
    flow: &mut Flow<'_>,
    saved: (&PendingOutcome, &RoomSnapshot),
) -> Result<(SettlementRequest, RoomSnapshot)> {
    observe::refill().await;
    let resumed = flow.change("resume").await?;
    require(
        resumed.phase == Phase::Settling {}
            && resumed.settlement
                == SettlementStatus::Pending {
                    hand_id: saved.0.identity().hand_id().into(),
                },
        "wire Resume queues storage without unpausing",
    )?;
    observe::preserved(saved.1, &resumed)?;
    let request = flow.request().await?;
    let outcome = request.outcome();
    require(
        outcome == saved.0
            && outcome.identity() == saved.0.identity()
            && outcome.canonical_payload() == saved.0.canonical_payload()
            && outcome.identity().payload_hash() == saved.0.identity().payload_hash()
            && outcome.start() == saved.0.start()
            && outcome.results() == saved.0.results(),
        "wire retry matches full independently saved original outcome, identity/bytes/hash/start/results",
    )?;
    flow.empty()?;
    let room = flow.room()?;
    let fresh = observe::fresh(flow.requester, room).await?;
    require(
        fresh.revision == resumed.revision
            && fresh.phase == resumed.phase
            && fresh.recipient.own_cards.len() == 2
            && fresh.showdown_reveals.is_empty()
            && resumed.showdown_reveals.is_empty()
            && fresh
                .recipient
                .own_cards
                .iter()
                .all(|card| !resumed.recipient.own_cards.contains(card)),
        "nonsubscriber sees only explicit fresh own-card projection, not implicit update or accounting",
    )?;
    Ok((request, resumed))
}

async fn duplicate(flow: &mut Flow<'_>, scenario: Scenario) -> Result {
    observe::refill().await;
    let error = match scenario {
        Scenario::RetryPause => ProtocolError::SettlementPending {},
        Scenario::RetryCloseBefore | Scenario::RetryCloseAfter => ProtocolError::RoomUnavailable {},
        Scenario::Between
        | Scenario::Subscribed
        | Scenario::Live
        | Scenario::Authority
        | Scenario::Expiry
        | Scenario::Revoked => return Err("not a retry scenario".into()),
    };
    flow.denied("resume", error).await
}

async fn finish(flow: &mut Flow<'_>, input: (Scenario, RoomSnapshot)) -> Result {
    match input.0 {
        Scenario::RetryPause => {
            flow.empty()?;
            flow.denied("start", ProtocolError::IllegalAction {})
                .await?;
            observe::refill().await;
            let resumed = flow.change("resume").await?;
            require(
                resumed.phase == Phase::ResultDisplay {},
                "storage Resume did not remove pause; separate postcommit Resume does",
            )?;
        }
        Scenario::RetryCloseBefore | Scenario::RetryCloseAfter => {
            lifecycle::terminal(flow.subscriber, &input.1).await?;
            lifecycle::terminal(flow.requester, &input.1).await?;
            require(
                flow.table
                    .members
                    .iter()
                    .all(|member| member.seat().is_err()),
                "close releases membership only after exact completion",
            )?;
            require(
                matches!(
                    flow.table.settlements.try_recv(),
                    Err(tokio::sync::mpsc::error::TryRecvError::Empty
                        | tokio::sync::mpsc::error::TryRecvError::Disconnected)
                ),
                "terminal close leaves no extra settlement request",
            )?;
        }
        Scenario::Between
        | Scenario::Subscribed
        | Scenario::Live
        | Scenario::Authority
        | Scenario::Expiry
        | Scenario::Revoked => return Err("not a retry scenario".into()),
    }
    Ok(())
}
