use super::{
    CUSTOM, custom,
    fixture::{Fixture, Result, creation, join},
};
use openholdem_backend::{
    chip_service::{prepare_custom_solver, with_custom_solver},
    engine::{chips::Denominations, nlhe::betting::Action},
    ws::{
        PreparedSettings, RoomHandle,
        commands::{ActionContext, ActorError},
        nlhe::{NlheAction, NlheAdapter, NlheGame},
        runtime::{CreatedRoom, RuntimeError},
    },
};

#[tokio::test]
async fn replaced_custom_lease_survives_eviction_and_rejections_then_plays_exactly() -> Result {
    let _serial = CUSTOM.lock().await;
    let mut fixture = Fixture::new().await?;
    let token = fixture.guest().await?;
    let created = fixture
        .rooms
        .create(fixture.context(&token), creation("Before lease")?)
        .await?;
    let member = &created.admission.handle;
    let settings = custom(4, true)?;
    fixture
        .rooms
        .update_settings(&created.actor, member, settings)
        .await?;
    let key = Denominations::new(&[1, 3, 4])?;
    let original =
        with_custom_solver(key.clone(), |table| Ok(std::ptr::from_ref(table).addr())).await?;
    for coin in 11..=19 {
        with_custom_solver(Denominations::new(&[1, coin])?, |_| Ok(())).await?;
    }
    let reused = with_custom_solver(key, |table| Ok(std::ptr::from_ref(table).addr())).await?;
    assert_eq!(reused, original);
    let wrong_lease = prepare_custom_solver(Denominations::new(&[1, 6])?).await?;
    let candidate = PreparedSettings::new(custom(6, true)?, move |settings, grants| {
        NlheGame::new(settings, grants, Some(wrong_lease))
    });
    let before_candidate = created.actor.snapshot::<NlheAdapter>(member).await?;
    assert!(matches!(
        created.actor.replace_settings(member, candidate).await,
        Err(ActorError::Engine(_))
    ));
    let after_candidate = created.actor.snapshot::<NlheAdapter>(member).await?;
    assert_eq!(after_candidate.revision, before_candidate.revision);
    assert_eq!(after_candidate.view, before_candidate.view);
    for coin in 21..=29 {
        with_custom_solver(Denominations::new(&[1, coin])?, |_| Ok(())).await?;
    }
    let guest = fixture.guest().await?;
    let joined = fixture
        .rooms
        .join(fixture.context(&guest), join(member.identity()))
        .await?;
    let settings = custom(6, true)?;
    let before = created.actor.snapshot::<NlheAdapter>(member).await?;

    let rejected = fixture
        .rooms
        .update_settings(&created.actor, member, settings)
        .await;

    assert!(matches!(
        rejected,
        Err(RuntimeError::Actor(ActorError::Engine(_)))
    ));
    assert_eq!(
        created.actor.snapshot::<NlheAdapter>(member).await?.view,
        before.view
    );
    play(&fixture, &created, &joined.handle).await?;
    let requests = fixture.owner.shutdown().await?;
    assert_eq!(requests.len(), 1);
    let outcome = requests.first().ok_or("outcome")?.outcome();
    assert_eq!(
        outcome
            .results()
            .iter()
            .map(|result| result.end_stack().value())
            .sum::<u64>(),
        4800
    );
    drop(requests);
    fixture.close().await
}

async fn play(fixture: &Fixture, created: &CreatedRoom, guest: &RoomHandle) -> Result {
    let member = &created.admission.handle;
    created.actor.start(member).await?;
    let started = created.actor.snapshot::<NlheAdapter>(member).await?;
    let settings = custom(8, false)?;
    assert!(matches!(
        fixture
            .rooms
            .update_settings(&created.actor, member, settings)
            .await,
        Err(RuntimeError::Actor(ActorError::Engine(_)))
    ));
    let unchanged = created.actor.snapshot::<NlheAdapter>(member).await?;
    assert_eq!(unchanged.revision, started.revision);
    assert_eq!(unchanged.turn, started.turn);
    assert_eq!(unchanged.view, started.view);
    act(created, guest, Action::Call).await?;
    let paid = created.actor.snapshot::<NlheAdapter>(member).await?;
    let caller = started.turn.ok_or("turn")?.player;
    let seat = paid
        .view
        .seats
        .iter()
        .find(|seat| seat.player_id == caller)
        .ok_or("seat")?;
    assert_eq!(seat.stack.value(), 2380);
    assert_eq!(
        seat.inventory.as_ref().ok_or("inventory")?.counts(),
        [4, 0, 594]
    );
    act(created, guest, Action::Fold).await?;
    let pending = created.actor.snapshot::<NlheAdapter>(member).await?;
    assert!(pending.settling);
    let settings = custom(6, true)?;
    assert!(matches!(
        fixture
            .rooms
            .update_settings(&created.actor, member, settings)
            .await,
        Err(RuntimeError::Actor(ActorError::Settling))
    ));
    let after = created.actor.snapshot::<NlheAdapter>(member).await?;
    assert_eq!(after.revision, pending.revision);
    assert_eq!(after.view, pending.view);
    Ok(())
}

async fn act(created: &CreatedRoom, guest: &RoomHandle, action: Action) -> Result {
    let member = &created.admission.handle;
    let snapshot = created.actor.snapshot::<NlheAdapter>(member).await?;
    let turn = snapshot.turn.ok_or("turn")?;
    let members = [member, guest];
    let requester = members
        .iter()
        .find(|member| {
            member
                .seat()
                .is_ok_and(|seat| seat.player_id == turn.player)
        })
        .ok_or("requester")?;
    let selection = match action {
        Action::Call => Some(vec![0, 0, 3]),
        Action::Fold => None,
        Action::Check | Action::BetTo(_) | Action::RaiseTo(_) | Action::AllIn => {
            return Err("unexpected proof action".into());
        }
    };
    created
        .actor
        .action::<NlheAdapter>(
            requester,
            (
                ActionContext {
                    room: snapshot.room,
                    revision: snapshot.revision,
                    hand: turn.hand,
                    turn: turn.id,
                },
                NlheAction { action, selection },
            ),
        )
        .await?;
    Ok(())
}
