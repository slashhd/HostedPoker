use super::{
    backend, fake,
    rooms::{self, Fixture, TestResult},
};
use backend::{
    engine::{money::ChipAmount, participants::Participant, traits::GameEngine},
    ws::{
        PreparedSettings,
        actor::RoomActor,
        clock::TokioClock,
        commands::{ActionContext, ActorError},
        game::RoomGame,
        settings::{RoomSettings, RoomSettingsInput},
    },
};
use std::sync::Arc;

#[tokio::test]
async fn generic_factory_rejections_preserve_the_engine_then_fresh_replacement_can_act()
-> TestResult {
    let mut fixture = Fixture::new().await?;
    let token = fixture.guest().await?;
    let owner = fixture
        .registry
        .create(fixture.context(&token), rooms::creation("Old", 6)?)
        .await?
        .handle;
    let (actor, handle, _settlements) =
        RoomActor::attach(&owner, fake::FakeGame::new, Arc::new(TokioClock))?;
    let task = tokio::spawn(actor.run());
    let before = handle.snapshot::<fake::Adapter>(&owner).await?;
    let settings = RoomSettings::parse(RoomSettingsInput::defaults("New")?)?;
    let candidates = [
        PreparedSettings::new(settings.clone(), |_, _| Err(ActorError::Invariant)),
        PreparedSettings::new(settings.clone(), |settings, grants| {
            let mut grants = grants.to_vec();
            let grant = grants.first_mut().ok_or(ActorError::Invariant)?;
            grant.participant = Participant::new(
                grant.participant.player_id(),
                None,
                ChipAmount::new(1000).map_err(|_| ActorError::Invariant)?,
            );
            fake::FakeGame::new(settings, &grants)
        }),
        PreparedSettings::new(settings.clone(), |settings, grants| {
            let mut grants = grants.to_vec();
            grants.first_mut().ok_or(ActorError::Invariant)?.inventory = None;
            fake::FakeGame::new(settings, &grants)
        }),
        PreparedSettings::new(settings.clone(), |settings, grants| {
            let mut engine = fake::FakeGame::new(settings, grants)?;
            engine.start_hand(
                engine.prepare_start(backend::engine::ids::HandId::from_uuid(uuid::Uuid::nil()))?,
            )?;
            Ok(engine)
        }),
    ];

    for candidate in candidates {
        assert!(handle.replace_settings(&owner, candidate).await.is_err());
        let after = handle.snapshot::<fake::Adapter>(&owner).await?;
        assert_eq!(after.view, before.view);
        assert_eq!(after.revision, before.revision);
        assert_eq!(owner.settings()?.name(), "Old");
        assert_eq!(owner.seat()?.stack.value(), 2000);
    }

    handle
        .replace_settings(&owner, PreparedSettings::new(settings, fake::FakeGame::new))
        .await?;
    handle.start(&owner).await?;
    let started = handle.snapshot::<fake::Adapter>(&owner).await?;
    let turn = started.turn.ok_or("turn")?;
    handle
        .action::<fake::Adapter>(
            &owner,
            (
                ActionContext {
                    room: started.room,
                    revision: started.revision,
                    hand: turn.hand,
                    turn: turn.id,
                },
                fake::Action::Step {},
            ),
        )
        .await?;
    assert_eq!(
        handle.snapshot::<fake::Adapter>(&owner).await?.view.steps,
        1
    );
    task.abort();
    assert!(task.await.is_err_and(|error| error.is_cancelled()));
    fixture.close().await
}
