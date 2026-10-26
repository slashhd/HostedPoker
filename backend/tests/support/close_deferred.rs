use super::{
    http::Http,
    support::Table,
    wire::{self, socket},
};
use openholdem_backend::{
    protocol::{
        dto::views::Phase,
        events::{ChangeKind, ServerMessage},
    },
    ws::{commands::ActorError, nlhe::NlheAdapter},
};
use std::time::Duration;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

pub async fn exercise(pending: bool) -> Result {
    let mut http = Http::new().await?;
    let mut table = None;
    let mut sockets = Vec::new();
    let result = scenario(&mut http, &mut table, (&mut sockets, pending))
        .await
        .map_err(|error| error.to_string());
    let mut cleanup = Ok(());
    for socket in &mut sockets {
        if let Err(error) = socket.close(None).await {
            cleanup = Err(error.to_string());
        }
    }
    drop(sockets);
    if let Some(mut table) = table {
        if result.is_err() {
            table.task.abort();
        }
        let joined = match tokio::time::timeout(Duration::from_secs(5), &mut table.task).await {
            Ok(joined) => joined,
            Err(error) => {
                table.task.abort();
                cleanup = Err(error.to_string());
                table.task.await
            }
        };
        match joined {
            Ok(Ok(())) => {}
            Err(error) if error.is_cancelled() && result.is_err() => {}
            other => cleanup = Err(format!("actor teardown: {other:?}")),
        }
    }
    let shutdown = http.close().await.map_err(|error| error.to_string());
    drop(http);
    cleanup?;
    shutdown?;
    result?;
    println!(
        "authenticated deferred Close: pending={pending}; acceptance without terminal; exact fixture receipt only; HandCompleted before RoomClosed at same committed revision; all owned resources cleaned; no DB durability claim"
    );
    Ok(())
}

async fn scenario(
    http: &mut Http,
    owned: &mut Option<Table>,
    inputs: (&mut Vec<socket::Socket>, bool),
) -> Result {
    let (sockets, pending) = inputs;
    *owned = Some(Table::new(&mut http.fixture, 2, 2).await?);
    let table = owned.as_mut().ok_or("table")?;
    let room = table.member(0)?.identity();
    let token = table.token(0)?.clone();
    sockets.push(socket::connect(http.address, &token).await?);
    sockets.push(socket::connect(http.address, &token).await?);
    let (observers, requesters) = sockets.split_at_mut(1);
    let observer = observers.first_mut().ok_or("observer")?;
    let requester = requesters.first_mut().ok_or("requester")?;
    wire::subscribe(observer, room).await?;
    let member = table.member(0)?;
    table.handle.start(member).await?;
    wire::require(
        socket::phase(observer).await? == Phase::Preflop {},
        "started",
    )?;
    if pending {
        table.fold().await?;
        wire::require(
            socket::phase(observer).await? == Phase::Settling {},
            "pending",
        )?;
    }
    let accepted = request_close(table, requester, pending).await?;
    wire::require(
        matches!(socket::receive(observer).await?, ServerMessage::RoomUpdated {
            change_kind: ChangeKind::StateChanged, snapshot, ..
        } if snapshot.revision.0 == accepted && snapshot.phase == if pending {
            Phase::Settling {}
        } else {
            Phase::Preflop {}
        }),
        "unsolicited intent update preserves actual phase at accepted revision",
    )?;
    complete(table, (observer, requester), pending).await?;
    let other = openholdem_backend::engine::ids::RoomId::from_uuid(uuid::Uuid::from_u128(9));
    let guest_token = table.token(1)?.clone();
    drop(
        http.fixture
            .service
            .reserve_seat(guest_token, other)
            .await?,
    );
    let observation = http.get(Some(&token), "/api/v1/rooms").await?.snapshot()?;
    wire::require(
        observation
            .rooms
            .iter()
            .all(|room| room.phase == Phase::Closed {} && u32::from(room.occupied_seats) == 0),
        "old attached room closed summary",
    )
}

async fn request_close(
    table: &Table,
    socket: &mut socket::Socket,
    pending: bool,
) -> Result<openholdem_backend::engine::money::Revision> {
    let member = table.member(0)?;
    let room = member.identity();
    wire::command(socket, room, "close").await?;
    let accepted = wire::accepted(socket).await?;
    wire::command(socket, room, "request_snapshot").await?;
    let ServerMessage::RoomSnapshot { snapshot, .. } = socket::receive(socket).await? else {
        return Err("close bypassed settlement instead of serving snapshot".into());
    };
    wire::require(
        snapshot.phase
            == if pending {
                Phase::Settling {}
            } else {
                Phase::Preflop {}
            },
        "actual pending phase",
    )?;
    wire::require(
        wire::accepted(socket).await? == accepted,
        "snapshot revision after intent",
    )?;
    wire::require(
        matches!(
            table.handle.request_close(member).await,
            Err(ActorError::Closed)
        ),
        "duplicate rejected",
    )?;
    wire::require(
        matches!(table.handle.pause(member).await, Err(ActorError::Closed)),
        "pause rejected",
    )?;
    wire::require(
        matches!(table.handle.resume(member).await, Err(ActorError::Closed)),
        "resume rejected",
    )?;
    Ok(accepted)
}

async fn complete(
    table: &mut Table,
    sockets: (&mut socket::Socket, &mut socket::Socket),
    pending: bool,
) -> Result {
    let (observer, requester) = sockets;
    let admin = table.player(0)?;
    if !pending {
        table.fold().await?;
        wire::require(
            socket::phase(observer).await? == Phase::Settling {},
            "actions continue",
        )?;
    }
    let request = tokio::time::timeout(Duration::from_secs(5), table.settlements.recv())
        .await?
        .ok_or("settlement")?;
    let member = table.member(0)?;
    let frozen = table.handle.snapshot::<NlheAdapter>(member).await?;
    wire::require(
        frozen.settling && frozen.view.last_result.is_none(),
        "no premature award",
    )?;
    let identity = request.outcome().identity();
    wire::require(
        request.acknowledge(identity),
        "exact fixture receipt delivered",
    )?;
    let ServerMessage::RoomUpdated {
        change_kind: ChangeKind::HandCompleted,
        snapshot,
        ..
    } = socket::receive(observer).await?
    else {
        return Err("completion must precede terminal".into());
    };
    let committed = frozen.revision.checked_next()?;
    wire::require(
        snapshot.recipient.player_id.0 == admin,
        "authenticated admin projection",
    )?;
    wire::require(
        snapshot.revision.0 == committed && snapshot.last_result.is_some(),
        "committed result",
    )?;
    for socket in [requester, observer] {
        wire::require(
            matches!(socket::receive(socket).await?, ServerMessage::RoomClosed { revision, .. } if revision.0 == committed),
            "terminal shares committed revision and follows completion",
        )?;
    }
    for member in &table.members {
        wire::require(member.seat().is_err(), "all memberships released")?;
    }
    wire::require(
        matches!(
            table.handle.snapshot::<NlheAdapter>(member).await,
            Err(ActorError::Closed)
        ),
        "old native snapshot fails",
    )
}
