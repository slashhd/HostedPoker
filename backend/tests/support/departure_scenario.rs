use super::{Result, Table, require, rooms, socket};
use openholdem_backend::{
    protocol::{dto::views::Phase, events::ServerMessage},
    ws::{commands::ActorError, nlhe::NlheAdapter},
};

pub async fn exercise(
    fixture: &rooms::Fixture,
    table: &mut Table,
    sockets: &mut [socket::Socket],
) -> Result {
    let expected = table.player(2)?;
    let balance = table.member(0)?.seat()?;
    let before = table
        .handle
        .snapshot::<NlheAdapter>(table.member(2)?)
        .await?;

    let receipt = table.handle.depart_between_hands(table.member(0)?).await?;

    require(
        receipt.admin == expected,
        "oldest connected over older held/younger connected",
    )?;
    require(
        receipt.revision == before.revision.checked_next()?,
        "one revision",
    )?;
    require(
        receipt.released_balance.stack == balance.stack
            && receipt.released_balance.inventory == balance.inventory,
        "exact cashout",
    )?;
    for observer in sockets.iter_mut() {
        let ServerMessage::RoomUpdated { snapshot, .. } = socket::receive(observer).await? else {
            return Err("departure update".into());
        };
        require(
            snapshot.admin_id.0 == expected && snapshot.seats.len() == 3,
            "wire admin and roster",
        )?;
        require(snapshot.revision.0 == receipt.revision, "wire revision")?;
        for seat in &snapshot.seats {
            require(
                seat.connected == (seat.player_id.0 != table.player(1)?),
                "shared connected facts",
            )?;
        }
    }
    require(
        table.member(2)?.seat()?.admin
            && !table.member(1)?.seat()?.admin
            && !table.member(3)?.seat()?.admin,
        "single authoritative role",
    )?;
    controls(fixture, table, sockets).await?;
    println!(
        "native departure: revision {}; exact cashout {}; oldest connected over older held/younger connected; WS role/connected coherent; old controls denied/new pause,resume,start accepted; global fence reused",
        receipt.revision.value(),
        receipt.released_balance.stack.value()
    );
    committed_departure(table, sockets).await
}

async fn controls(
    fixture: &rooms::Fixture,
    table: &Table,
    sockets: &mut [socket::Socket],
) -> Result {
    require(
        matches!(
            table.handle.pause(table.member(0)?).await,
            Err(ActorError::Forbidden)
        ),
        "old controls deny",
    )?;
    require(
        matches!(
            table.handle.start(table.member(0)?).await,
            Err(ActorError::Forbidden)
        ),
        "old start deny",
    )?;
    let request = rooms::creation("Fence reuse", 2)?;
    let reused = fixture
        .registry
        .create(fixture.context(table.token(0)?), request)
        .await?;
    require(reused.granted, "global fence reusable after receipt")?;
    let logout = rooms::logout(table.token(0)?)?;
    require(
        matches!(
            fixture.service.mutate(logout).await,
            Err(openholdem_backend::auth::AuthError::Seated)
        ),
        "new reservation retained",
    )?;
    table.handle.pause(table.member(2)?).await?;
    phases(sockets, Phase::Paused {}).await?;
    table.handle.resume(table.member(2)?).await?;
    phases(sockets, Phase::Waiting {}).await?;
    table.handle.start(table.member(2)?).await?;
    phases(sockets, Phase::Preflop {}).await?;
    Ok(())
}

async fn phases(sockets: &mut [socket::Socket], expected: Phase) -> Result {
    for observer in sockets {
        require(socket::phase(observer).await? == expected, "observed phase")?;
    }
    Ok(())
}

async fn committed_departure(table: &mut Table, sockets: &mut [socket::Socket]) -> Result {
    table.handle.pause(table.member(2)?).await?;
    phases(sockets, Phase::Preflop {}).await?;
    table.fold().await?;
    phases(sockets, Phase::Preflop {}).await?;
    table.fold().await?;
    phases(sockets, Phase::Settling {}).await?;
    let request = table.settlements.recv().await.ok_or("prepared outcome")?;
    let identity = request.outcome().identity();
    require(
        request.acknowledge(identity),
        "fixture exact acknowledgement",
    )?;
    phases(sockets, Phase::Paused {}).await?;
    let before = table
        .handle
        .snapshot::<NlheAdapter>(table.member(3)?)
        .await?;
    let result = before.view.last_result.clone().ok_or("committed result")?;
    let departing = table.player(2)?;
    let balance = table.member(2)?.seat()?;
    require(
        balance.stack.value() == 1990,
        "committed small-blind balance",
    )?;

    let receipt = table.handle.depart_between_hands(table.member(2)?).await?;

    let sockets = sockets.get_mut(1..).ok_or("remaining observer")?;
    phases(sockets, Phase::Paused {}).await?;
    let after = table
        .handle
        .snapshot::<NlheAdapter>(table.member(3)?)
        .await?;
    require(
        after.view.last_result == Some(result.clone()),
        "retained result",
    )?;
    require(
        after.turn == before.turn && after.turn.is_none(),
        "at-rest turn preserved",
    )?;
    require(
        after.revision == before.revision.checked_next()?,
        "committed release revision",
    )?;
    require(
        receipt.released_balance.stack == balance.stack
            && receipt.released_balance.inventory == balance.inventory,
        "exact committed balance",
    )?;
    require(
        table.member(3)?.occupancy()?.1.value() == 6000 - balance.stack.value(),
        "circulation subtraction",
    )?;
    require(
        receipt.admin == table.player(3)?,
        "committed admin succession",
    )?;
    table.handle.resume(table.member(3)?).await?;
    phases(sockets, Phase::ResultDisplay {}).await?;
    table.handle.start(table.member(3)?).await?;
    phases(sockets, Phase::Preflop {}).await?;
    let next = table
        .handle
        .snapshot::<NlheAdapter>(table.member(3)?)
        .await?;
    require(
        next.view.last_result == Some(result),
        "next deal retains result",
    )?;
    require(
        next.view
            .seats
            .iter()
            .all(|seat| seat.player_id != departing),
        "departed excluded",
    )?;
    let positions: Vec<_> = next
        .view
        .seats
        .iter()
        .map(|seat| (seat.seat.value(), seat.hand_commitment.value()))
        .collect();
    require(
        positions == [(1, 20), (3, 10)],
        "retained previous BB progression",
    )?;
    println!(
        "exact fixture commit only: paused admin cashout1990 retains result; next BB 3->1/button-SB3; departed seat2 excluded; no DB durability claim"
    );
    Ok(())
}
