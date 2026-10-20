use openholdem_backend::{
    engine::{ids, money::Revision},
    protocol::{
        dto::{
            counts::OccupiedSeats,
            rest::RestRequest,
            settings::{ChipMode, ChipSelection},
            views::{LobbySnapshot, Phase, RoomSummary},
        },
        export::fixtures,
    },
    ws::settings::{RoomSettings, RoomSettingsInput},
};

pub fn lobby(
    name: &str,
    count: u32,
    custom: bool,
) -> Result<LobbySnapshot, Box<dyn std::error::Error>> {
    let mut settings = fixtures()?
        .rest_request
        .into_iter()
        .find_map(|request| match request {
            RestRequest::CreateRoom { settings, .. } => Some(settings),
            _ => None,
        })
        .ok_or("settings fixture")?;
    let mut input = RoomSettingsInput::defaults(name)?;
    if custom {
        let amount = 100_000.try_into()?;
        input.bounds.minimum = amount;
        input.bounds.starting = amount;
        input.bounds.maximum = amount;
        input.custom = Some(
            (1..=8)
                .map(|value| (value, if value == 8 { 12_500 } else { 0 }))
                .collect(),
        );
        settings.min_buy_in = amount.into();
        settings.max_buy_in = amount.into();
        settings.starting_stack = amount.into();
        settings.chip_mode = ChipMode::Custom {
            starting_inventory: (1..=8)
                .map(|value| {
                    Ok(ChipSelection {
                        denomination: openholdem_backend::engine::money::ChipAmount::new(value)?
                            .into(),
                        count: (if value == 8 { 12_500 } else { 0 }).try_into()?,
                    })
                })
                .collect::<Result<_, Box<dyn std::error::Error>>>()?,
        };
    }
    RoomSettings::parse(input)?;
    name.clone_into(&mut settings.name);
    let alphabet = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let rooms = (0..count)
        .map(|index| {
            let suffix: String = [index / 32, index % 32]
                .into_iter()
                .map(|value| {
                    alphabet
                        .get(usize::try_from(value)?)
                        .copied()
                        .map(char::from)
                        .ok_or_else(|| "code index".into())
                })
                .collect::<Result<_, Box<dyn std::error::Error>>>()?;
            Ok(RoomSummary {
                room_id: ids::RoomId::from_uuid(uuid::Uuid::from_u128(u128::from(index) + 1))
                    .into(),
                incarnation_id: uuid::Uuid::from_u128(u128::from(index) + 1000).into(),
                code: format!("ABCDEF{suffix}"),
                name: name.to_owned(),
                occupied_seats: OccupiedSeats::try_from(1)?,
                settings: settings.clone(),
                locked: index % 2 == 0,
                phase: Phase::Waiting {},
            })
        })
        .collect::<Result<_, Box<dyn std::error::Error>>>()?;
    Ok(LobbySnapshot {
        revision: Revision::new(0).into(),
        rooms,
    })
}
