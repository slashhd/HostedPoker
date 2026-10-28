use super::{Result, observe, scenario::Flow};
use crate::{
    http::Http,
    rooms, socket,
    wire::{self, require},
};
use futures_util::StreamExt;
use openholdem_backend::{
    auth::{AuthError, Timestamp},
    engine::ids::RoomId,
    protocol::{errors::ProtocolError, events::ServerMessage},
    ws::{RoomIdentity, commands::ActorError, nlhe::NlheAdapter},
};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug)]
pub struct Clock(AtomicU64);

impl Clock {
    pub const fn new() -> Self {
        Self(AtomicU64::new(1_000_000))
    }
}

impl openholdem_backend::auth::Clock for Clock {
    fn now(&self) -> std::result::Result<Timestamp, AuthError> {
        Timestamp::new(self.0.load(Ordering::SeqCst))
    }
}

pub async fn authority(flow: &mut Flow<'_>, http: &mut Http) -> Result {
    let before = flow.native().await?;
    let room = flow.room()?;
    for kind in ["pause", "resume"] {
        wire::command(flow.subscriber, room, kind).await?;
        observe::ack(
            flow.subscriber,
            before.revision,
            Some(ProtocolError::Forbidden {}),
        )
        .await?;
    }
    let foreign_token = http.fixture.guest().await?;
    let creation = rooms::creation("Foreign", 2)?;
    let foreign = http
        .fixture
        .registry
        .create(http.fixture.context(&foreign_token), creation)
        .await?;
    for (identity, expected) in [
        (
            RoomIdentity {
                incarnation_id: uuid::Uuid::from_u128(99),
                ..room
            },
            ProtocolError::RoomUnavailable {},
        ),
        (foreign.handle.identity(), ProtocolError::Forbidden {}),
        (
            RoomIdentity {
                room_id: RoomId::from_uuid(uuid::Uuid::from_u128(98)),
                ..room
            },
            ProtocolError::RoomUnavailable {},
        ),
    ] {
        for kind in ["pause", "resume"] {
            observe::refill().await;
            wire::command(flow.requester, identity, kind).await?;
            boundary_error(flow.requester, &expected).await?;
        }
    }
    for member in [flow.table.member(1)?, &foreign.handle] {
        require(
            matches!(
                flow.table.handle.pause(member).await,
                Err(ActorError::Forbidden)
            ) && matches!(
                flow.table.handle.resume(member).await,
                Err(ActorError::Forbidden)
            ),
            "native nonadmin/foreign controls remain Forbidden",
        )?;
    }
    let after = flow.native().await?;
    require(
        before.revision == after.revision && before.view == after.view && before.turn == after.turn,
        "wire and native authority denials leave room unchanged",
    )?;
    flow.empty()?;
    Ok(())
}

async fn boundary_error(socket: &mut socket::Socket, expected: &ProtocolError) -> Result {
    require(
        matches!(socket::receive(socket).await?, ServerMessage::Error { error, .. } if error == *expected),
        "exact foreign or released membership wire authority error",
    )
}

pub async fn revoked(flow: &mut Flow<'_>) -> Result {
    let room = flow.room()?;
    flow.table
        .handle
        .depart_between_hands(flow.table.member(0)?)
        .await?;
    observe::update(
        flow.subscriber,
        openholdem_backend::protocol::events::ChangeKind::StateChanged,
    )
    .await?;
    let before = flow
        .table
        .handle
        .snapshot::<NlheAdapter>(flow.table.member(1)?)
        .await?;
    for kind in ["pause", "resume"] {
        wire::command(flow.requester, room, kind).await?;
        boundary_error(flow.requester, &ProtocolError::Forbidden {}).await?;
    }
    require(
        matches!(
            flow.table.handle.pause(flow.table.member(0)?).await,
            Err(ActorError::Forbidden)
        ) && matches!(
            flow.table.handle.resume(flow.table.member(0)?).await,
            Err(ActorError::Forbidden)
        ),
        "released admin membership cannot use native controls",
    )?;
    let after = flow
        .table
        .handle
        .snapshot::<NlheAdapter>(flow.table.member(1)?)
        .await?;
    require(
        before.revision == after.revision && before.view == after.view && before.turn == after.turn,
        "released wire membership denials preserve remaining actor state",
    )?;
    flow.empty()
}

pub async fn expiry(flow: &mut Flow<'_>, input: (&mut Http, &Clock)) -> Result {
    let (http, clock) = input;
    let room = flow.room()?;
    flow.extra
        .push(socket::connect(http.address, flow.table.token(0)?).await?);
    clock.0.fetch_add(86_399, Ordering::SeqCst);
    let token = http.fixture.guest().await?;
    let member = http
        .fixture
        .registry
        .join(http.fixture.context(&token), rooms::join(room))
        .await?
        .handle;
    observe::update(
        flow.subscriber,
        openholdem_backend::protocol::events::ChangeKind::StateChanged,
    )
    .await?;
    let before = flow.table.handle.snapshot::<NlheAdapter>(&member).await?;
    clock.0.fetch_add(1, Ordering::SeqCst);
    expired_control(flow.requester, (room, "pause")).await?;
    expired_control(
        flow.extra
            .first_mut()
            .ok_or("second expired admin socket")?,
        (room, "resume"),
    )
    .await?;
    require(
        matches!(
            flow.table.handle.pause(flow.table.member(0)?).await,
            Err(ActorError::Forbidden)
        ) && matches!(
            flow.table.handle.resume(flow.table.member(0)?).await,
            Err(ActorError::Forbidden)
        ),
        "expired admin native controls Forbidden",
    )?;
    let after = flow.table.handle.snapshot::<NlheAdapter>(&member).await?;
    require(
        before.revision == after.revision && before.view == after.view && before.turn == after.turn,
        "expired wire controls cannot mutate actor or enqueue",
    )?;
    flow.empty()?;
    flow.table.members.push(member);
    flow.table.tokens.push(token);
    Ok(())
}

async fn expired_control(socket: &mut socket::Socket, input: (RoomIdentity, &str)) -> Result {
    wire::command(socket, input.0, input.1).await?;
    let frame = tokio::time::timeout(super::BOUND, socket.next()).await?;
    require(
        matches!(
            frame,
            None | Some(Err(_) | Ok(tokio_tungstenite::tungstenite::Message::Close(_)))
        ),
        "expired authenticated socket closes without protected result or data",
    )
}
