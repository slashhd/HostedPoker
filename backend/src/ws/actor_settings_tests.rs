use super::{Fixture, TestResult, fake};
use crate::{
    engine::{ids::HandId, money::Revision},
    ws::{
        PreparedSettings,
        commands::ActorError,
        game::RoomGame,
        settings::{RoomSettings, RoomSettingsInput},
    },
};

#[tokio::test]
async fn lifetime_first_hand_marker_rejects_even_with_one_member_and_fresh_waiting_engine()
-> TestResult {
    let mut fixture = Fixture::new().await?;
    fixture.actor.hand = Some(HandId::from_uuid(uuid::Uuid::nil()));
    let session = fixture.member.session.clone();
    let settings = RoomSettings::parse(RoomSettingsInput::defaults("Forbidden")?)?;

    let result = fixture.actor.replace_settings(
        &session,
        PreparedSettings::new(settings, fake::FakeGame::new),
    );

    assert!(result.is_err());
    assert_eq!(fixture.actor.members.len(), 1);
    assert!(fixture.actor.turn.is_none());
    assert_eq!(
        fixture.actor.engine.public_phase(),
        crate::protocol::dto::views::Phase::Waiting {}
    );
    assert_eq!(fixture.actor.revision.value(), 0);
    assert_eq!(fixture.member.settings()?.name(), "Unit");
    fixture.close().await
}

#[tokio::test]
async fn revision_exhaustion_rejects_without_changing_grant_or_configuration() -> TestResult {
    let mut fixture = Fixture::new().await?;
    fixture.actor.revision = Revision::new(u64::MAX);
    let session = fixture.member.session.clone();
    let settings = RoomSettings::parse(RoomSettingsInput::defaults("Forbidden")?)?;

    let result = fixture.actor.replace_settings(
        &session,
        PreparedSettings::new(settings, fake::FakeGame::new),
    );

    assert!(matches!(result, Err(ActorError::Invariant)));
    assert_eq!(fixture.actor.revision.value(), u64::MAX);
    assert_eq!(fixture.member.settings()?.name(), "Unit");
    assert_eq!(fixture.member.seat()?.stack.value(), 2000);
    fixture.close().await
}

#[tokio::test]
async fn poisoned_publication_rejects_candidate_before_swapping_the_old_engine() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let room = std::sync::Arc::clone(&fixture.actor.room);
    let poisoned = std::thread::spawn(move || {
        let _guard = room.owner.lock().expect("test owner lock");
        panic!("deliberate publication poison");
    })
    .join();
    assert!(poisoned.is_err());
    let session = fixture.member.session.clone();
    let mut input = RoomSettingsInput::defaults("Forbidden")?;
    input.bounds.starting = crate::engine::money::ChipAmount::new(4000)?;

    let result = fixture.actor.replace_settings(
        &session,
        PreparedSettings::new(RoomSettings::parse(input)?, fake::FakeGame::new),
    );

    assert!(matches!(result, Err(ActorError::Invariant)));
    assert_eq!(fixture.actor.settings.name(), "Unit");
    assert_eq!(fixture.actor.revision.value(), 0);
    assert_eq!(fixture.actor.circulating.value(), 2000);
    assert_eq!(
        fixture
            .actor
            .engine
            .balance(session.principal().player_id())?
            .stack
            .value(),
        2000
    );
    fixture.actor.room.owner.clear_poison();
    fixture.start()?;
    fixture.close().await
}

#[tokio::test]
async fn incompatible_stable_index_rejects_reduced_capacity() -> TestResult {
    let mut fixture = Fixture::new().await?;
    fixture
        .actor
        .members
        .values_mut()
        .next()
        .ok_or("member")?
        .index = 5;
    let session = fixture.member.session.clone();
    let mut input = RoomSettingsInput::defaults("Too small")?;
    input.seats = 2;

    let result = fixture.actor.replace_settings(
        &session,
        PreparedSettings::new(RoomSettings::parse(input)?, fake::FakeGame::new),
    );

    assert!(result.is_err());
    assert_eq!(fixture.actor.revision.value(), 0);
    assert_eq!(fixture.actor.settings.seats().value(), 6);
    fixture.close().await
}
