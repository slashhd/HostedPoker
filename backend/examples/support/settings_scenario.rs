use super::{Result, require, rooms, wire};
use openholdem_backend::{
    engine::money::ChipAmount,
    protocol::{
        dto::{
            settings::TurnTimer,
            views::{Phase, RoomSnapshot},
        },
        events::ServerMessage,
    },
    ws::{
        PreparedSettings, RoomHandle,
        commands::ActorError,
        mailbox::ActorHandle,
        nlhe::{NlheAdapter, NlheGame},
        settings::{RoomSettings, RoomSettingsInput},
    },
};
use std::time::Duration;

pub struct Table<'a> {
    pub owner: &'a RoomHandle,
    pub handle: &'a ActorHandle<NlheGame>,
}

impl Table<'_> {
    async fn replace_and_observe(&self, socket: &mut wire::Socket) -> Result<RoomSnapshot> {
        let owner = self.owner;
        let handle = self.handle;
        let identity = owner.identity();
        let before = owner.seat()?;
        handle.check_settings(owner).await?;
        let prepared = candidate()?;
        let revision = handle.replace_settings(owner, prepared).await?;
        let updated = update(socket).await?;
        let seat = owner.seat()?;
        require(
            revision.value() == 1 && updated.revision.0 == revision,
            "one settings revision",
        )?;
        require(
            owner.identity() == identity
                && (seat.index, seat.player_id, seat.admin)
                    == (before.index, before.player_id, before.admin),
            "stable identity and admin grant",
        )?;
        require(
            seat.stack.value() == 4000
                && seat.inventory.ok_or("inventory")?.value().value() == 4000
                && owner.occupancy()?.1.value() == 4000,
            "replacement inventory and circulating grant",
        )?;
        require(
            updated.settings.name == "After"
                && u32::from(updated.settings.seats) == 2
                && updated.settings.small_blind.0.value() == 25
                && updated.settings.big_blind.0.value() == 50
                && updated.settings.starting_stack.0.value() == 4000
                && updated.settings.timer == TurnTimer::Seconds15 {},
            "wire replacement settings",
        )?;
        require(
            updated.admin_id.0 == seat.player_id
                && updated.phase == Phase::Waiting {}
                && updated.seats.first().ok_or("wire seat")?.stack.0.value() == 4000,
            "wire grant role and phase",
        )?;
        Ok(updated)
    }

    pub async fn exercise(
        &self,
        fixture: &mut rooms::Fixture,
        socket: &mut wire::Socket,
    ) -> Result {
        let owner = self.owner;
        let handle = self.handle;
        let identity = owner.identity();
        let updated = self.replace_and_observe(socket).await?;
        let observer_token = fixture.guest().await?;
        let observer = fixture.service.authenticate(observer_token).await?;
        let lobby = fixture.registry.lobby_snapshot(&observer).await?;
        let summary = lobby.rooms.first().ok_or("public room summary")?;
        require(
            summary.settings == updated.settings && summary.phase == updated.phase,
            "coherent public lobby settings and phase",
        )?;
        let token = fixture.guest().await?;
        let mut invalid = rooms::join(identity);
        invalid.buy_in = Some(ChipAmount::new(500)?);
        require(
            fixture
                .registry
                .join(fixture.context(&token), invalid)
                .await
                .is_err(),
            "new bounds reject explicit buy-in",
        )?;
        let member = fixture
            .registry
            .join(fixture.context(&token), rooms::join(identity))
            .await?
            .handle;
        require(
            member.seat()?.stack.value() == 4000,
            "new default admission grant",
        )?;
        let admitted = update(socket).await?;
        let before_denial = handle.snapshot::<NlheAdapter>(owner).await?;
        let prepared = candidate()?;
        require(
            matches!(
                handle.replace_settings(&member, prepared).await,
                Err(ActorError::Forbidden)
            ),
            "non-admin edit denied",
        )?;
        let unchanged = handle.snapshot::<NlheAdapter>(owner).await?;
        require(
            unchanged.revision == before_denial.revision
                && unchanged.view == before_denial.view
                && unchanged.turn == before_denial.turn
                && owner.settings()?.name() == "After",
            "denial leaves state unchanged",
        )?;
        let start = tokio::time::Instant::now();
        handle.start(owner).await?;
        let finish = tokio::time::Instant::now();
        let started = handle.snapshot::<NlheAdapter>(owner).await?;
        let deadline = started.turn.ok_or("started turn")?.deadline;
        require(
            deadline >= start + Duration::from_secs(15)
                && deadline <= finish + Duration::from_secs(15),
            "new authoritative deadline",
        )?;
        let wire_started = update(socket).await?;
        let mut stacks: Vec<_> = wire_started
            .seats
            .iter()
            .map(|seat| seat.stack.0.value())
            .collect();
        stacks.sort_unstable();
        let turn = wire_started.turn.ok_or("wire turn")?;
        let interval = turn
            .deadline
            .0
            .value()
            .checked_sub(wire_started.server_time.0.value())
            .ok_or("wire deadline precedes server time")?;
        require(
            wire_started.phase == Phase::Preflop {}
                && stacks == [3950, 3975]
                && wire_started.settings == updated.settings
                && admitted.settings == updated.settings
                && (14_900..=15_000).contains(&interval),
            "WS start uses replaced blinds settings and deadline",
        )?;
        let lobby = fixture.registry.lobby_snapshot(&observer).await?;
        require(
            lobby.rooms.first().ok_or("started summary")?.phase == Phase::Preflop {},
            "public started phase",
        )?;
        Ok(())
    }
}

fn candidate() -> Result<PreparedSettings<NlheGame>> {
    let mut input = RoomSettingsInput::defaults("After")?;
    input.seats = 2;
    input.bounds.starting = ChipAmount::new(4000)?;
    input.bounds.small_blind = ChipAmount::new(25)?;
    input.bounds.big_blind = ChipAmount::new(50)?;
    input.timer_seconds = 15;
    Ok(PreparedSettings::new(
        RoomSettings::parse(input)?,
        |settings, grants| NlheGame::new(settings, grants, None),
    ))
}
async fn update(socket: &mut wire::Socket) -> Result<RoomSnapshot> {
    match wire::receive(socket).await? {
        ServerMessage::RoomUpdated { snapshot, .. } => Ok(snapshot),
        other => Err(format!("expected room update: {other:?}").into()),
    }
}
