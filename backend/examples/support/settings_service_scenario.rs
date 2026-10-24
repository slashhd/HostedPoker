use super::{Result, fixture, require, wire};
use futures_util::SinkExt;
use openholdem_backend::{
    auth::SessionToken,
    engine::money::ChipAmount,
    protocol::{
        dto::{rest::RestResponse, views::RoomSnapshot},
        events::ServerMessage,
    },
    ws::{
        commands::ActorError,
        runtime::{CreatedRoom, RuntimeError},
        settings::{RoomSettings, RoomSettingsInput},
    },
};
use serde_json::json;
use std::net::SocketAddr;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};
use tokio_tungstenite::tungstenite::Message;

pub struct Table<'a> {
    pub created: &'a CreatedRoom,
    pub address: SocketAddr,
    pub token: &'a SessionToken,
}

impl Table<'_> {
    pub async fn exercise(
        &self,
        fixture: &mut fixture::Fixture,
        socket: &mut wire::Socket,
    ) -> Result {
        let member = &self.created.admission.handle;
        let actor = &self.created.actor;
        socket.send(Message::Text(json!({"type":"subscribe_room","protocolVersion":1,"commandId":"00000000-0000-0000-0000-000000000002","roomId":member.identity().room_id.to_string(),"incarnationId":member.identity().incarnation_id.to_string()}).to_string().into())).await?;
        require(
            matches!(
                wire::receive(socket).await?,
                ServerMessage::RoomSnapshot { .. }
            ),
            "initial authenticated snapshot",
        )?;
        require(
            matches!(
                wire::receive(socket).await?,
                ServerMessage::CommandResult { .. }
            ),
            "subscribe acknowledgement",
        )?;
        for (coin, visuals) in [(4, true), (6, false)] {
            let settings = candidate(coin, visuals)?;
            let revision = fixture
                .rooms
                .update_settings(actor, member, settings)
                .await?;
            let updated = update(socket).await?;
            require(updated.revision.0 == revision, "settings revision")?;
            let wire_seat = updated.seats.first().ok_or("wire seat")?;
            require(
                wire_seat.stack.0.value() == 2400
                    && wire_seat.inventory.is_some() == visuals
                    && updated.settings.visuals_enabled == visuals,
                "authenticated WS grant and presentation",
            )?;
            require(
                updated.settings.starting_stack.0.value() == 2400
                    && updated.settings.min_buy_in.0.value() == 2400
                    && updated.settings.max_buy_in.0.value() == 2400,
                "fixed custom bounds",
            )?;
            let seat = member.seat()?;
            require(
                seat.stack.value() == 2400 && seat.inventory.is_some() == visuals,
                "custom grant and presentation",
            )?;
            if let Some(inventory) = seat.inventory {
                require(
                    inventory.counts() == [0, 0, 600] && inventory.value().value() == 2400,
                    "exact custom initial counts",
                )?;
            }
            self.discovery(&updated).await?;
        }
        self.admission(fixture, socket).await
    }

    async fn admission(&self, fixture: &mut fixture::Fixture, socket: &mut wire::Socket) -> Result {
        let member = &self.created.admission.handle;
        let actor = &self.created.actor;
        let token = fixture.guest().await?;
        let mut invalid = fixture::join(member.identity());
        invalid.buy_in = Some(ChipAmount::new(2000)?);
        require(
            fixture
                .rooms
                .join(fixture.context(&token), invalid)
                .await
                .is_err(),
            "new fixed bounds",
        )?;
        let joined = fixture
            .rooms
            .join(fixture.context(&token), fixture::join(member.identity()))
            .await?;
        require(
            joined.granted
                && joined.handle.seat()?.stack.value() == 2400
                && joined.handle.seat()?.inventory.is_none(),
            "numeric custom default admission",
        )?;
        let admitted = update(socket).await?;
        self.discovery(&admitted).await?;
        let repeated = fixture
            .rooms
            .join(fixture.context(&token), fixture::join(member.identity()))
            .await?;
        require(
            !repeated.granted && member.occupancy()?.1.value() == 4800,
            "no repeated grants",
        )?;
        let before = actor
            .snapshot::<openholdem_backend::ws::nlhe::NlheAdapter>(member)
            .await?;
        let settings = candidate(4, true)?;
        require(
            matches!(
                fixture
                    .rooms
                    .update_settings(actor, &joined.handle, settings)
                    .await,
                Err(RuntimeError::Actor(ActorError::Forbidden))
            ),
            "denied non-admin update",
        )?;
        let after = actor
            .snapshot::<openholdem_backend::ws::nlhe::NlheAdapter>(member)
            .await?;
        require(
            after.revision == before.revision && after.view == before.view,
            "denied edit unchanged",
        )?;
        self.discovery(&admitted).await?;
        actor.start(member).await?;
        let started = update(socket).await?;
        require(
            started.turn.is_some() && started.seats.iter().all(|seat| seat.inventory.is_none()),
            "numeric custom lease remains playable",
        )?;
        self.discovery(&started).await
    }

    async fn discovery(&self, expected: &RoomSnapshot) -> Result {
        let mut socket = TcpStream::connect(self.address).await?;
        let request = format!(
            "GET /api/v1/rooms HTTP/1.1\r\nHost: localhost\r\nCookie: __Host-openholdem={}\r\nConnection: close\r\n\r\n",
            self.token.expose()
        );
        socket.write_all(request.as_bytes()).await?;
        let mut bytes = Vec::new();
        socket.take(262_144).read_to_end(&mut bytes).await?;
        let response = String::from_utf8(bytes)?;
        let (headers, body) = response.split_once("\r\n\r\n").ok_or("HTTP headers")?;
        require(
            headers.starts_with("HTTP/1.1 200")
                && headers
                    .to_ascii_lowercase()
                    .contains("cache-control: no-store"),
            "authenticated HTTP discovery",
        )?;
        let RestResponse::Rooms { snapshot, .. } = serde_json::from_str(body)? else {
            return Err("expected HTTP rooms".into());
        };
        let summary = snapshot.rooms.first().ok_or("HTTP room summary")?;
        require(
            summary.settings == expected.settings
                && summary.phase == expected.phase
                && usize::try_from(u32::from(summary.occupied_seats))? == expected.seats.len(),
            "HTTP and authenticated WS coherent settings/phase/occupancy",
        )
    }
}

fn candidate(coin: u64, visuals: bool) -> Result<RoomSettings> {
    let mut input = RoomSettingsInput::defaults("Service custom")?;
    input.seats = 2;
    input.bounds.starting = ChipAmount::new(2400)?;
    input.custom = Some(vec![(1, 0), (3, 0), (coin, u32::try_from(2400 / coin)?)]);
    input.visuals = visuals;
    Ok(RoomSettings::parse(input)?)
}

async fn update(socket: &mut wire::Socket) -> Result<RoomSnapshot> {
    match wire::receive(socket).await? {
        ServerMessage::RoomUpdated { snapshot, .. } => Ok(snapshot),
        _ => Err("expected room update".into()),
    }
}
