use super::{
    CloseTiming, Owned, Result, checks, opening,
    transitions::{self, Channels},
};
use crate::{
    http::Http,
    socket,
    support::Table,
    wire::{self, require},
};
use openholdem_backend::{
    engine::outcome::PendingOutcome,
    protocol::{
        dto::views::RoomSnapshot,
        errors::ProtocolError,
        events::{CommandStatus, ServerMessage},
    },
    ws::{commands::ActorError, settlement_port::SettlementRequest},
};

struct Flow<'a> {
    http: &'a Http,
    table: &'a mut Table,
    channels: Channels<'a>,
}

struct Frozen {
    outcome: PendingOutcome,
    views: Vec<RoomSnapshot>,
}

pub async fn run(http: &mut Http, owned: &mut Owned, timing: CloseTiming) -> Result {
    owned.table = Some(Table::new(&mut http.fixture, 2, 2).await?);
    let table = owned.table.as_mut().ok_or("owned Table")?;
    for token in &table.tokens {
        owned
            .subscribers
            .push(socket::connect(http.address, token).await?);
    }
    owned.requester = Some(socket::connect(http.address, table.token(0)?).await?);
    let lobby_token = http.fixture.guest().await?;
    owned.lobby = Some(socket::connect(http.address, &lobby_token).await?);
    for subscriber in &mut owned.subscribers {
        wire::subscribe(subscriber, table.member(0)?.identity()).await?;
    }
    let mut flow = Flow {
        http,
        table,
        channels: Channels {
            subscribers: &mut owned.subscribers,
            requester: owned.requester.as_mut().ok_or("owned requester")?,
            lobby: owned.lobby.as_mut().ok_or("owned lobby")?,
            timing,
        },
    };
    let frozen = flow.begin().await?;
    flow.settle(frozen).await
}

impl Flow<'_> {
    async fn begin(&mut self) -> Result<Frozen> {
        let previous = match self.channels.timing {
            CloseTiming::AfterCommit => {
                opening::prior_commit(self.table, &mut self.channels).await?
            }
            CloseTiming::BeforeFailure | CloseTiming::AfterFailure => Vec::new(),
        };
        let pending = self.channels.open(self.table).await?;
        match self.channels.timing {
            CloseTiming::AfterCommit => require(
                previous.len() == pending.len(),
                "prior results for every recipient",
            )?,
            CloseTiming::BeforeFailure | CloseTiming::AfterFailure => {}
        }
        for (view, previous) in pending.iter().zip(&previous) {
            require(
                view.last_result.as_ref() == Some(previous),
                "prior exact committed result retained",
            )?;
        }
        let original = transitions::request(self.table).await?;
        let outcome = original.outcome().clone();
        require(
            pending
                .iter()
                .all(|view| view.hand_id == Some(outcome.identity().hand_id().into())),
            "first frozen request is the current observed hand",
        )?;
        for view in &pending {
            for seat in &view.seats {
                let start = outcome
                    .start()
                    .participant(seat.player_id.0)?
                    .starting_stack();
                require(
                    seat.stack.0 == start.checked_sub(seat.hand_commitment.0)?,
                    "pending seats retain starting stack minus held commitments, not prepared awards",
                )?;
            }
        }
        opening::subscribe_lobby(&mut self.channels, pending.first().ok_or("pending")?).await?;
        let before_failure = match self.channels.timing {
            CloseTiming::BeforeFailure => {
                let intent = self.channels.close(self.table).await?;
                transitions::preserved(&pending, &intent)?;
                checks::revision_next(&pending, &intent)?;
                checks::ordinary_closed(self.table, &intent).await?;
                intent
            }
            CloseTiming::AfterFailure | CloseTiming::AfterCommit => pending,
        };
        require(
            original.fail(),
            "failure delivered only; await real Failed event next",
        )?;
        let mut views = self.channels.observe(self.table, true).await?;
        transitions::preserved(&before_failure, &views)?;
        checks::revision_next(&before_failure, &views)?;
        checks::stable(self.http, self.table, &views).await?;
        match self.channels.timing {
            CloseTiming::AfterFailure => {
                let intent = self.channels.close(self.table).await?;
                transitions::preserved(&views, &intent)?;
                checks::revision_next(&views, &intent)?;
                views = intent;
            }
            CloseTiming::BeforeFailure | CloseTiming::AfterCommit => {}
        }
        checks::denied(self.table, &views).await?;
        let nonadmin = self
            .channels
            .subscribers
            .get_mut(1)
            .ok_or("nonadmin socket")?;
        wire::command(nonadmin, self.table.member(0)?.identity(), "resume").await?;
        require(
            matches!(
                socket::receive(nonadmin).await?,
                ServerMessage::CommandResult {
                    command_id,
                    revision,
                    status: CommandStatus::Rejected { error: ProtocolError::Forbidden {} },
                    ..
                } if command_id.0.to_string() == "00000000-0000-0000-0000-000000000002"
                    && revision == views.first().ok_or("failed view")?.revision
            ),
            "nonadmin wire Resume Forbidden with exact commandId and unchanged failed revision",
        )?;
        checks::unchanged(self.table, &views).await?;
        Ok(Frozen { outcome, views })
    }

    async fn settle(&mut self, frozen: Frozen) -> Result {
        let (retry_request, resumed) = self.retry(&frozen.outcome).await?;
        transitions::preserved(&frozen.views, &resumed)?;
        checks::revision_next(&frozen.views, &resumed)?;
        checks::stable(self.http, self.table, &resumed).await?;
        let duplicate = self.table.handle.resume(self.table.member(0)?).await;
        let rejected = match self.channels.timing {
            CloseTiming::BeforeFailure | CloseTiming::AfterFailure => {
                matches!(duplicate, Err(ActorError::Closed))
            }
            CloseTiming::AfterCommit => matches!(duplicate, Err(ActorError::Settling)),
        };
        require(
            rejected,
            "in-flight duplicate preserves Close/Settling guard",
        )?;
        checks::unchanged(self.table, &resumed).await?;
        require(
            retry_request.fail(),
            "second failure delivered, not processing acknowledgement",
        )?;
        let failed_again = self.channels.observe(self.table, true).await?;
        transitions::preserved(&frozen.views, &failed_again)?;
        checks::revision_next(&resumed, &failed_again)?;
        checks::stable(self.http, self.table, &failed_again).await?;
        let (exact, final_pending) = self.retry(&frozen.outcome).await?;
        transitions::preserved(&failed_again, &final_pending)?;
        checks::revision_next(&failed_again, &final_pending)?;
        checks::stable(self.http, self.table, &final_pending).await?;
        require(
            exact.acknowledge(frozen.outcome.identity()),
            "exact fixture receipt delivered, not DB durability",
        )?;
        self.channels
            .complete(self.table, final_pending.first().ok_or("final pending")?)
            .await?;
        checks::released(self.http, self.table).await
    }

    async fn retry(
        &mut self,
        saved: &PendingOutcome,
    ) -> Result<(SettlementRequest, Vec<RoomSnapshot>)> {
        let accepted = self.table.handle.resume(self.table.member(0)?).await?;
        let resumed = self.channels.observe(self.table, false).await?;
        require(
            resumed.iter().all(|view| view.revision.0 == accepted),
            "retry acceptance revision",
        )?;
        let request = transitions::request(self.table).await?;
        transitions::identical(saved, &request)?;
        checks::empty(self.table)?;
        Ok((request, resumed))
    }
}
