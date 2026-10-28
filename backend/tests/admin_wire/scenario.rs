use super::{Owned, Result, Scenario, lifecycle, observe, retry, security};
use crate::{
    http::Http,
    socket,
    support::Table,
    wire::{self, require},
};
use openholdem_backend::{
    engine::nlhe::view::PlayerView,
    protocol::{dto::views::RoomSnapshot, errors::ProtocolError, events::ChangeKind},
    ws::{RoomIdentity, commands::Snapshot, nlhe::NlheAdapter, settlement_port::SettlementRequest},
};

pub(super) struct Flow<'a> {
    pub table: &'a mut Table,
    pub requester: &'a mut socket::Socket,
    pub subscriber: &'a mut socket::Socket,
    pub extra: &'a mut Vec<socket::Socket>,
}

pub async fn run(
    http: &mut Http,
    owned: &mut Owned,
    input: (Scenario, &security::Clock),
) -> Result {
    owned.table = Some(Table::new(&mut http.fixture, 2, 2).await?);
    let table = owned.table.as_mut().ok_or("owned table")?;
    owned
        .sockets
        .push(socket::connect(http.address, table.token(0)?).await?);
    owned
        .sockets
        .push(socket::connect(http.address, table.token(1)?).await?);
    let (requesters, subscribers) = owned.sockets.split_at_mut(1);
    let mut flow = Flow {
        table,
        requester: requesters.first_mut().ok_or("requester")?,
        subscriber: subscribers.first_mut().ok_or("subscriber")?,
        extra: &mut owned.extra,
    };
    let room = flow.room()?;
    wire::subscribe(flow.subscriber, room).await?;
    match input.0 {
        Scenario::Between => lifecycle::between(&mut flow).await?,
        Scenario::Subscribed => lifecycle::subscribed(&mut flow).await?,
        Scenario::Live => lifecycle::live(&mut flow).await?,
        Scenario::RetryPause | Scenario::RetryCloseBefore | Scenario::RetryCloseAfter => {
            retry::run(&mut flow, input.0).await?;
        }
        Scenario::Authority => security::authority(&mut flow, http).await?,
        Scenario::Expiry => security::expiry(&mut flow, (http, input.1)).await?,
        Scenario::Revoked => security::revoked(&mut flow).await?,
    }
    let (status, raw) = http.get(flow.table.tokens.last(), "/api/v1/rooms").await?;
    let listing = crate::http::snapshot(status, serde_json::from_str(&raw)?)?;
    let expected = if matches!(input.0, Scenario::Authority) {
        2
    } else {
        1
    };
    require(
        listing.rooms.len() == expected,
        "room summaries after administration",
    )
}

impl Flow<'_> {
    pub fn room(&self) -> Result<RoomIdentity> {
        Ok(self.table.member(0)?.identity())
    }

    pub async fn native(&self) -> Result<Snapshot<PlayerView>> {
        Ok(self
            .table
            .handle
            .snapshot::<NlheAdapter>(self.table.member(0)?)
            .await?)
    }

    pub async fn change(&mut self, kind: &str) -> Result<RoomSnapshot> {
        let revision = self.native().await?.revision.checked_next()?;
        let room = self.room()?;
        wire::command(self.requester, room, kind).await?;
        observe::ack(self.requester, revision, None).await?;
        let change = match kind {
            "start" => ChangeKind::HandStarted,
            _ => ChangeKind::StateChanged,
        };
        let view = observe::update(self.subscriber, change).await?;
        require(
            view.revision.0 == revision,
            "publication matches accepted revision",
        )?;
        Ok(view)
    }

    pub async fn denied(&mut self, kind: &str, error: ProtocolError) -> Result {
        let before = self.native().await?;
        let room = self.room()?;
        wire::command(self.requester, room, kind).await?;
        observe::ack(self.requester, before.revision, Some(error)).await?;
        let after = self.native().await?;
        require(
            before.revision == after.revision
                && before.turn == after.turn
                && before.view == after.view
                && before.phase == after.phase,
            "rejected wire command is mutation-free",
        )?;
        self.empty()
    }

    pub fn empty(&mut self) -> Result {
        require(
            matches!(
                self.table.settlements.try_recv(),
                Err(tokio::sync::mpsc::error::TryRecvError::Empty)
            ),
            "no extra settlement queued",
        )
    }

    pub async fn request(&mut self) -> Result<SettlementRequest> {
        Ok(
            tokio::time::timeout(super::BOUND, self.table.settlements.recv())
                .await?
                .ok_or("settlement request")?,
        )
    }

    pub async fn pending(&mut self) -> Result<RoomSnapshot> {
        self.table.fold().await?;
        observe::update(self.subscriber, ChangeKind::StateChanged).await
    }
}
