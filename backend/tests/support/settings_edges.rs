use super::{
    rooms::{self, Fixture, TestResult},
    *,
};
use backend::{
    auth::{AuthError, Clock, Timestamp},
    engine::nlhe::betting::Action,
    protocol::dto::views::Phase,
    ws::{
        PreparedSettings,
        admission::CreateRoom,
        commands::{ActionContext, ActorError},
        nlhe::NlheAction,
    },
};
use std::sync::atomic::{AtomicU64, Ordering};

fn candidate() -> Result<PreparedSettings<NlheGame>, Box<dyn std::error::Error>> {
    Ok(PreparedSettings::new(
        RoomSettings::parse(RoomSettingsInput::defaults("Candidate")?)?,
        |settings, grants| NlheGame::new(settings, grants, None),
    ))
}

#[tokio::test]
async fn paused_first_hand_failure_still_allows_replacement_without_resuming() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let token = fixture.guest().await?;
    let owner = fixture
        .registry
        .create(fixture.context(&token), rooms::creation("Old", 6)?)
        .await?
        .handle;
    let (actor, handle, _settlements) = RoomActor::attach(
        &owner,
        |s, g| NlheGame::new(s, g, None),
        Arc::new(TokioClock),
    )?;
    let task = tokio::spawn(actor.run());
    assert!(handle.start(&owner).await.is_err());
    handle.pause(&owner).await?;
    let before = handle.snapshot::<NlheAdapter>(&owner).await?;

    let revision = handle.replace_settings(&owner, candidate()?).await?;

    let after = handle.snapshot::<NlheAdapter>(&owner).await?;
    assert_eq!(revision, before.revision.checked_next()?);
    assert_eq!(after.phase, Phase::Paused {});
    assert!(matches!(
        handle.start(&owner).await,
        Err(ActorError::Paused)
    ));
    assert_eq!(owner.settings()?.name(), "Candidate");
    task.abort();
    assert!(task.await.is_err_and(|error| error.is_cancelled()));
    fixture.close().await
}

#[tokio::test]
async fn advisory_preflight_does_not_reserve_a_sole_seat_or_admin_authority() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let token = fixture.guest().await?;
    let owner = fixture
        .registry
        .create(fixture.context(&token), rooms::creation("Old", 6)?)
        .await?
        .handle;
    let (actor, handle, _settlements) = RoomActor::attach(
        &owner,
        |s, g| NlheGame::new(s, g, None),
        Arc::new(TokioClock),
    )?;
    let task = tokio::spawn(actor.run());
    handle.check_settings(&owner).await?;
    let token = fixture.guest().await?;
    let joined = fixture
        .registry
        .join(fixture.context(&token), rooms::join(owner.identity()))
        .await?
        .handle;
    handle.pause(&owner).await?;
    let before = handle.snapshot::<NlheAdapter>(&owner).await?;

    assert!(handle.replace_settings(&owner, candidate()?).await.is_err());

    assert!(matches!(
        handle.check_settings(&joined).await,
        Err(ActorError::Forbidden)
    ));
    assert!(matches!(
        handle.replace_settings(&joined, candidate()?).await,
        Err(ActorError::Forbidden)
    ));
    let after = handle.snapshot::<NlheAdapter>(&owner).await?;
    assert_eq!(after.revision, before.revision);
    assert_eq!(after.view, before.view);
    assert_eq!(owner.settings()?.name(), "Old");
    assert_eq!(owner.occupancy()?.1.value(), 4000);
    task.abort();
    assert!(task.await.is_err_and(|error| error.is_cancelled()));
    fixture.close().await
}

#[tokio::test]
async fn foreign_room_and_live_pending_and_committed_hands_reject_without_mutation() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let token = fixture.guest().await?;
    let owner = fixture
        .registry
        .create(fixture.context(&token), rooms::creation("Old", 6)?)
        .await?
        .handle;
    let foreign_token = fixture.guest().await?;
    let foreign = fixture
        .registry
        .create(
            fixture.context(&foreign_token),
            rooms::creation("Foreign", 6)?,
        )
        .await?
        .handle;
    let (actor, handle, mut settlements) = RoomActor::attach(
        &owner,
        |s, g| NlheGame::new(s, g, None),
        Arc::new(TokioClock),
    )?;
    let task = tokio::spawn(actor.run());
    assert!(matches!(
        handle.replace_settings(&foreign, candidate()?).await,
        Err(ActorError::Forbidden)
    ));
    let guest = fixture.guest().await?;
    let joined = fixture
        .registry
        .join(fixture.context(&guest), rooms::join(owner.identity()))
        .await?
        .handle;
    handle.start(&owner).await?;
    let before = handle.snapshot::<NlheAdapter>(&owner).await?;

    assert!(handle.replace_settings(&owner, candidate()?).await.is_err());

    let after = handle.snapshot::<NlheAdapter>(&owner).await?;
    assert_eq!(after.revision, before.revision);
    assert_eq!(after.turn, before.turn);
    assert_eq!(after.view, before.view);
    let turn = before.turn.ok_or("turn")?;
    let acting = if owner.seat()?.player_id == turn.player {
        &owner
    } else {
        &joined
    };
    handle
        .action::<NlheAdapter>(
            acting,
            (
                ActionContext {
                    room: before.room,
                    revision: before.revision,
                    hand: turn.hand,
                    turn: turn.id,
                },
                NlheAction {
                    action: Action::Fold,
                    selection: None,
                },
            ),
        )
        .await?;
    let receipt = settlements.recv().await.ok_or("receipt")?;
    let pending = handle.snapshot::<NlheAdapter>(&owner).await?;
    assert!(matches!(
        handle.replace_settings(&owner, candidate()?).await,
        Err(ActorError::Settling)
    ));
    assert_eq!(
        handle.snapshot::<NlheAdapter>(&owner).await?.revision,
        pending.revision
    );
    let identity = receipt.outcome().identity();
    assert!(receipt.acknowledge(identity));
    handle.pause(&owner).await?;
    assert!(handle.replace_settings(&owner, candidate()?).await.is_err());
    assert_eq!(owner.settings()?.name(), "Old");
    task.abort();
    assert!(task.await.is_err_and(|error| error.is_cancelled()));
    fixture.close().await
}

#[derive(Debug)]
struct AuthClock(AtomicU64);
impl Clock for AuthClock {
    fn now(&self) -> Result<Timestamp, AuthError> {
        Timestamp::new(self.0.load(Ordering::SeqCst))
    }
}

#[tokio::test]
async fn expired_session_rejects_prepared_candidate_without_changing_publication() -> TestResult {
    let clock = Arc::new(AuthClock(AtomicU64::new(1_000_000)));
    let mut fixture = Fixture::with_clock(clock.clone()).await?;
    let token = fixture.guest().await?;
    let owner = fixture
        .registry
        .create(
            fixture.context(&token),
            CreateRoom {
                hidden: false,
                settings: RoomSettings::parse(RoomSettingsInput::defaults("Old")?)?,
                password: None,
            },
        )
        .await?
        .handle;
    let (actor, handle, _settlements) = RoomActor::attach(
        &owner,
        |s, g| NlheGame::new(s, g, None),
        Arc::new(TokioClock),
    )?;
    let task = tokio::spawn(actor.run());
    handle.check_settings(&owner).await?;
    clock.0.fetch_add(24 * 60 * 60, Ordering::SeqCst);

    assert!(matches!(
        handle.replace_settings(&owner, candidate()?).await,
        Err(ActorError::Forbidden)
    ));

    assert!(matches!(
        handle.check_settings(&owner).await,
        Err(ActorError::Forbidden)
    ));
    task.abort();
    assert!(task.await.is_err_and(|error| error.is_cancelled()));
    fixture.close().await
}
