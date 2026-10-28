use super::{BOUND, CloseTiming, Result, observations};
use crate::{
    socket,
    support::Table,
    wire::{self, require},
};
use openholdem_backend::{
    engine::outcome::PendingOutcome,
    protocol::{
        dto::views::{Phase, RoomSnapshot, SettlementStatus},
        events::{ChangeKind, ServerMessage},
    },
    ws::{commands::ActorError, nlhe::NlheAdapter, settlement_port::SettlementRequest},
};

pub struct Channels<'a> {
    pub subscribers: &'a mut [socket::Socket],
    pub requester: &'a mut socket::Socket,
    pub lobby: &'a mut socket::Socket,
    pub timing: CloseTiming,
}

pub async fn request(table: &mut Table) -> Result<SettlementRequest> {
    Ok(tokio::time::timeout(BOUND, table.settlements.recv())
        .await?
        .ok_or("owned settlement request")?)
}

pub fn identical(saved: &PendingOutcome, request: &SettlementRequest) -> Result {
    let retried = request.outcome();
    require(
        retried == saved
            && retried.identity() == saved.identity()
            && retried.canonical_payload() == saved.canonical_payload()
            && retried.identity().payload_hash() == saved.identity().payload_hash()
            && retried.start() == saved.start()
            && retried.results() == saved.results(),
        "retry equals independently saved first PendingOutcome, bytes/hash/identity/start/results",
    )
}

pub fn preserved(before: &[RoomSnapshot], after: &[RoomSnapshot]) -> Result {
    require(before.len() == after.len(), "same recipients")?;
    for (original, delivered) in before.iter().zip(after) {
        observations::preserved(original, delivered)?;
    }
    Ok(())
}

impl Channels<'_> {
    pub async fn open(&mut self, table: &Table) -> Result<Vec<RoomSnapshot>> {
        table.handle.start(table.member(0)?).await?;
        for subscriber in &mut *self.subscribers {
            let started = observations::update(subscriber, ChangeKind::HandStarted).await?;
            require(started.phase == Phase::Preflop {}, "one genuine hand start")?;
        }
        table.fold().await?;
        let mut pending = Vec::new();
        for (index, subscriber) in self.subscribers.iter_mut().enumerate() {
            let snapshot = observations::update(subscriber, ChangeKind::StateChanged).await?;
            observations::status(&snapshot, false)?;
            require(
                snapshot.recipient.player_id.0 == table.player(index)?
                    && snapshot.recipient.own_cards.len() == 2
                    && snapshot.showdown_reveals.is_empty(),
                "each authenticated dealt recipient sees only its own cards after fold resolution",
            )?;
            pending.push(snapshot);
        }
        let first = pending.first().ok_or("first recipient")?;
        let second = pending.get(1).ok_or("second recipient")?;
        require(
            first
                .recipient
                .own_cards
                .iter()
                .all(|card| !second.recipient.own_cards.contains(card)),
            "recipient-private card sets are distinct and unrevealed",
        )?;
        Ok(pending)
    }

    pub async fn observe(&mut self, table: &Table, failed: bool) -> Result<Vec<RoomSnapshot>> {
        tokio::time::pause();
        tokio::time::advance(std::time::Duration::from_millis(1_200)).await;
        tokio::time::resume();
        let mut views = Vec::new();
        for subscriber in &mut *self.subscribers {
            let delivered = observations::update(subscriber, ChangeKind::StateChanged).await?;
            observations::status(&delivered, failed)?;
            let fresh = observations::fresh(subscriber, table.member(0)?.identity()).await?;
            observations::status(&fresh, failed)?;
            require(
                fresh.revision == delivered.revision,
                "fresh and unsolicited revision",
            )?;
            observations::preserved(&delivered, &fresh)?;
            views.push(delivered);
        }
        let first = views.first().ok_or("subscribed observation")?;
        let requester = observations::fresh(self.requester, table.member(0)?.identity()).await?;
        observations::status(&requester, failed)?;
        require(
            requester.revision == first.revision,
            "nonsubscriber fresh snapshot revision",
        )?;
        observations::preserved(first, &requester)?;
        observations::lobby_update(self.lobby, first).await?;
        Ok(views)
    }

    pub async fn close(&mut self, table: &Table) -> Result<Vec<RoomSnapshot>> {
        let member = table.member(0)?;
        let before = table.handle.snapshot::<NlheAdapter>(member).await?;
        wire::command(self.requester, member.identity(), "close").await?;
        let accepted = wire::accepted(self.requester).await?;
        require(
            accepted == before.revision.checked_next()?,
            "Close intent increments exactly once",
        )?;
        let mut views = Vec::new();
        for subscriber in &mut *self.subscribers {
            let intent = observations::update(subscriber, ChangeKind::StateChanged).await?;
            require(
                intent.revision.0 == accepted,
                "consume intent ordinary before next control",
            )?;
            require(
                intent.phase == before.phase,
                "Close preserves actual pending or failed phase",
            )?;
            observations::status(&intent, before.phase == Phase::PersistenceFailed {})?;
            views.push(intent);
        }
        let fresh = observations::fresh(self.requester, member.identity()).await?;
        require(
            fresh.revision.0 == accepted,
            "Close requester stays nonsubscribed",
        )?;
        observations::status(&fresh, before.phase == Phase::PersistenceFailed {})?;
        require(
            matches!(
                table.handle.request_close(member).await,
                Err(ActorError::Closed)
            ),
            "duplicate Close",
        )?;
        require(
            matches!(table.handle.pause(member).await, Err(ActorError::Closed)),
            "Pause under Close",
        )?;
        Ok(views)
    }

    pub async fn complete(&mut self, table: &Table, pending: &RoomSnapshot) -> Result {
        let committed = pending.revision.0.checked_next()?;
        for subscriber in &mut *self.subscribers {
            let completed = observations::update(subscriber, ChangeKind::HandCompleted).await?;
            let result = completed.last_result.as_ref().ok_or("committed result")?;
            require(
                completed.room_id == pending.room_id
                    && completed.incarnation_id == pending.incarnation_id
                    && completed.revision.0 == committed
                    && Some(result.hand_id) == pending.hand_id
                    && completed.hand_id == pending.hand_id
                    && completed.turn.is_none()
                    && completed.settlement
                        == SettlementStatus::Committed {
                            hand_id: result.hand_id,
                        },
                "HandCompleted for same frozen hand at exact committed revision, no intervening new hand",
            )?;
            match self.timing {
                CloseTiming::BeforeFailure | CloseTiming::AfterFailure => {
                    terminal(subscriber, pending, committed).await?;
                }
                CloseTiming::AfterCommit => {}
            }
        }
        match self.timing {
            CloseTiming::AfterCommit => {
                wire::command(self.requester, table.member(0)?.identity(), "close").await?;
                let closed = wire::accepted(self.requester).await?;
                for subscriber in &mut *self.subscribers {
                    terminal(subscriber, pending, closed).await?;
                }
                terminal(self.requester, pending, closed).await?;
            }
            CloseTiming::BeforeFailure | CloseTiming::AfterFailure => {
                terminal(self.requester, pending, committed).await?;
            }
        }
        for member in &table.members {
            require(
                member.seat().is_err(),
                "membership released after matching terminals observed",
            )?;
        }
        require(
            matches!(
                table.handle.snapshot::<NlheAdapter>(table.member(0)?).await,
                Err(ActorError::Closed)
            ),
            "native old snapshot unavailable after terminal",
        )
    }
}

async fn terminal(
    socket: &mut socket::Socket,
    pending: &RoomSnapshot,
    committed: openholdem_backend::engine::money::Revision,
) -> Result {
    require(
        matches!(socket::receive(socket).await?, ServerMessage::RoomClosed { room_id, incarnation_id, revision, .. }
            if room_id == pending.room_id && incarnation_id == pending.incarnation_id && revision.0 == committed),
        "next frame is matching terminal, not ordinary/completion/new hand",
    )
}
