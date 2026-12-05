use super::*;
use crate::{
    auth::test_database::TemporaryDatabase,
    db::Database,
    engine::ids::RoomId,
    ws::{RoomIdentity, ownership::RoomOwner, settings::RoomSettingsInput},
};
use std::sync::Mutex;
use uuid::Uuid;

#[tokio::test]
async fn held_observation_encodes_original_settings_when_publication_has_advanced()
-> Result<(), Box<dyn std::error::Error>> {
    let disk = TemporaryDatabase::new()?;
    let database = Database::open(&disk.path()).await?;
    let observation = PublicRoomObservation {
        access: super::super::access::AccessPolicy::default().view("ABCDEFGH"),
        occupied: 1,
        phase: Phase::Paused {},
        settings: RoomSettings::parse(RoomSettingsInput::defaults("Observed")?)?,
    };
    let mut input = RoomSettingsInput::defaults("Newer publication")?;
    input.seats = 2;
    input.timer_seconds = 60;
    let room = Room {
        identity: RoomIdentity {
            room_id: RoomId::from_uuid(Uuid::nil()),
            incarnation_id: Uuid::nil(),
        },
        code: "ABCDEFGH".to_owned(),
        database: database.clone(),
        owner: Mutex::new(RoomOwner {
            access: super::super::access::AccessPolicy::default(),
            settings: RoomSettings::parse(input)?,
            state: OwnerState::Stopped,
        }),
        lobby: std::sync::Weak::new(),
    };

    let summary = encode(&room, observation)?.ok_or("visible room")?;

    assert_eq!(summary.name, "Observed");
    assert_eq!(summary.settings.name, "Observed");
    assert_eq!(u32::from(summary.settings.seats), 6);
    assert_eq!(
        summary.settings.timer,
        crate::protocol::dto::settings::TurnTimer::Seconds30 {}
    );
    assert_eq!(u32::from(summary.occupied_seats), 1);
    assert_eq!(summary.phase, Phase::Paused {});
    drop(room);
    database.pool().close().await;
    Ok(())
}
