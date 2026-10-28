use super::{Result, observe, scenario::Flow};
use crate::{
    socket,
    wire::{self, require},
};
use openholdem_backend::protocol::{
    dto::views::{Phase, SettlementStatus},
    errors::ProtocolError,
    events::{ChangeKind, ServerMessage},
};

pub async fn between(flow: &mut Flow<'_>) -> Result {
    let room = flow.room()?;
    let before = observe::fresh(flow.requester, room).await?;
    let paused = flow.change("pause").await?;
    require(
        paused.phase == Phase::Paused {},
        "between-hand pause effective",
    )?;
    let owner = observe::fresh(flow.requester, room).await?;
    observe::preserved(&before, &owner)?;
    flow.denied("start", ProtocolError::IllegalAction {})
        .await?;
    let waiting = flow.change("resume").await?;
    require(
        waiting.phase == Phase::Waiting {},
        "separate Resume unpauses",
    )?;
    flow.change("start").await?;
    require(
        flow.native().await?.turn.is_some()
            && flow.table.player(1)? == waiting.recipient.player_id.0,
        "wire start reaches native actor",
    )?;
    flow.pending().await?;
    let request = flow.request().await?;
    let identity = request.outcome().identity();
    require(request.acknowledge(identity), "exact fixture receipt")?;
    observe::update(flow.subscriber, ChangeKind::HandCompleted).await?;
    Ok(())
}

pub async fn subscribed(flow: &mut Flow<'_>) -> Result {
    let room = flow.room()?;
    wire::subscribe(flow.requester, room).await?;
    let before = flow.native().await?;
    for (kind, phase) in [("pause", Phase::Paused {}), ("resume", Phase::Waiting {})] {
        wire::command(flow.requester, room, kind).await?;
        let own = observe::update(flow.requester, ChangeKind::StateChanged).await?;
        observe::ack(flow.requester, own.revision.0, None).await?;
        let other = observe::update(flow.subscriber, ChangeKind::StateChanged).await?;
        require(
            own.phase == phase
                && other.phase == phase
                && own.revision == other.revision
                && own.recipient.player_id != other.recipient.player_id,
            "subscribed requester update precedes exact ACK, recipient projections stay distinct",
        )?;
    }
    require(
        flow.native().await?.revision == before.revision.checked_next()?.checked_next()?,
        "two control revisions",
    )
}

pub async fn live(flow: &mut Flow<'_>) -> Result {
    let started = flow.change("start").await?;
    let before = flow.native().await?;
    tokio::time::pause();
    tokio::time::advance(std::time::Duration::from_secs(7)).await;
    tokio::time::resume();
    let requested = flow.change("pause").await?;
    let after = flow.native().await?;
    require(
        after.turn == before.turn && after.view == before.view && after.phase == before.phase,
        "live wire Pause retains exact native turn/generation/hand/deadline/view",
    )?;
    observe::preserved(&started, &requested)?;
    flow.denied("resume", ProtocolError::IllegalAction {})
        .await?;
    let pending = flow.pending().await?;
    require(
        pending.phase == Phase::Settling {},
        "requested pause not effective before receipt",
    )?;
    let request = flow.request().await?;
    flow.denied("resume", ProtocolError::SettlementPending {})
        .await?;
    let identity = request.outcome().identity();
    require(
        request.acknowledge(identity),
        "exact receipt delivered once",
    )?;
    let committed = observe::update(flow.subscriber, ChangeKind::HandCompleted).await?;
    require(
        committed.phase == Phase::Paused {}
            && committed.revision.0 == pending.revision.0.checked_next()?
            && committed.settlement
                == SettlementStatus::Committed {
                    hand_id: identity.hand_id().into(),
                },
        "exact success activates pause once",
    )?;
    flow.empty()?;
    flow.denied("start", ProtocolError::IllegalAction {})
        .await?;
    super::observe::refill().await;
    let resumed = flow.change("resume").await?;
    require(
        resumed.phase == Phase::ResultDisplay {},
        "only postcommit Resume unpauses",
    )?;
    Ok(())
}

pub async fn terminal(
    socket: &mut socket::Socket,
    snapshot: &openholdem_backend::protocol::dto::views::RoomSnapshot,
) -> Result {
    require(
        matches!(socket::receive(socket).await?, ServerMessage::RoomClosed { room_id, incarnation_id, revision, .. } if room_id == snapshot.room_id && incarnation_id == snapshot.incarnation_id && revision == snapshot.revision),
        "completion precedes matching terminal with no intervening frames",
    )
}
