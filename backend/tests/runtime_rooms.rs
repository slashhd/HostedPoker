//! Public production creation and admission consumer.
#[path = "runtime/fixture.rs"]
mod fixture;

use fixture::{Fixture, Result, creation, join};
use openholdem_backend::{
    auth::Password,
    engine::nlhe::betting::Action,
    ws::{
        admission::{AdmissionError, CreateRoom, JoinRoom, JoinTarget},
        commands::ActionContext,
        nlhe::{NlheAction, NlheAdapter},
        runtime::RuntimeError,
        settings::{RoomSettings, RoomSettingsInput},
    },
};

#[tokio::test]
async fn automatic_custom_and_numeric_creation_run_real_actors() -> Result {
    let mut fixture = Fixture::new().await?;
    for (custom, visuals) in [(false, true), (true, true), (true, false)] {
        let token = fixture.guest().await?;
        let mut input = RoomSettingsInput::defaults("Runtime consumer")?;
        input.visuals = visuals;
        if custom {
            input.custom = Some(vec![(1, 0), (3, 0), (4, 500)]);
        }

        let created = fixture
            .rooms
            .create(
                fixture.context(&token),
                CreateRoom {
                    hidden: false,
                    settings: RoomSettings::parse(input)?,
                    password: None,
                },
            )
            .await?;

        let snapshot = created
            .actor
            .snapshot::<NlheAdapter>(&created.admission.handle)
            .await?;
        let seat = snapshot.view.seats.first().ok_or("missing creator")?;
        assert_eq!(seat.stack.value(), 2000);
        assert_eq!(seat.inventory.is_some(), visuals);
        if custom && visuals {
            assert_eq!(
                seat.inventory.as_ref().ok_or("inventory")?.counts(),
                [0, 0, 500]
            );
        }
        let guest = fixture.guest().await?;
        fixture
            .rooms
            .join(
                fixture.context(&guest),
                join(created.admission.handle.identity()),
            )
            .await?;
        created.actor.start(&created.admission.handle).await?;
        assert!(
            created
                .actor
                .snapshot::<NlheAdapter>(&created.admission.handle)
                .await?
                .turn
                .is_some()
        );
        println!(
            "live actor custom={custom} visuals={visuals} room={:?}",
            snapshot.room
        );
    }
    fixture.close().await
}

#[tokio::test]
async fn password_and_code_admission_use_same_live_registry() -> Result {
    let mut fixture = Fixture::new().await?;
    let creator = fixture.guest().await?;
    let guest = fixture.guest().await?;
    let mut request = creation("Locked runtime")?;
    request.password = Some(Password::room("room password")?);
    let created = fixture
        .rooms
        .create(fixture.context(&creator), request)
        .await?;
    let code = created.admission.handle.code()?.to_owned();
    let denied = fixture
        .rooms
        .join(
            fixture.context(&guest),
            JoinRoom {
                target: JoinTarget::Code(code.clone()),
                password: None,
                buy_in: None,
            },
        )
        .await;
    assert!(matches!(
        denied,
        Err(RuntimeError::Admission(AdmissionError::Password))
    ));

    let admitted = fixture
        .rooms
        .join(
            fixture.context(&guest),
            JoinRoom {
                target: JoinTarget::Code(code),
                password: Some(Password::room("room password")?),
                buy_in: None,
            },
        )
        .await?;

    let repeated = fixture
        .registry
        .join(
            fixture.context(&guest),
            JoinRoom {
                target: JoinTarget::Room(created.admission.handle.identity()),
                password: Some(Password::room("room password")?),
                buy_in: None,
            },
        )
        .await?;
    assert!(admitted.granted && !repeated.granted);
    let snapshot = created
        .actor
        .snapshot::<NlheAdapter>(&admitted.handle)
        .await?;
    assert_eq!(snapshot.view.seats.len(), 2);
    assert_eq!(created.admission.handle.occupancy()?.1.value(), 4000);
    fixture.close().await
}

#[tokio::test]
async fn pending_outcome_remains_unawarded_until_durable_integration() -> Result {
    for take_before_shutdown in [true, false] {
        let mut fixture = Fixture::new().await?;
        let creator = fixture.guest().await?;
        let guest = fixture.guest().await?;
        let created = fixture
            .rooms
            .create(fixture.context(&creator), creation("Pending")?)
            .await?;
        let joined = fixture
            .rooms
            .join(
                fixture.context(&guest),
                join(created.admission.handle.identity()),
            )
            .await?;
        let members = [&created.admission.handle, &joined.handle];
        created.actor.start(members[0]).await?;
        let snapshot = created.actor.snapshot::<NlheAdapter>(members[0]).await?;
        let turn = snapshot.turn.ok_or("missing turn")?;
        let folder = members
            .into_iter()
            .find(|member| {
                member
                    .seat()
                    .is_ok_and(|seat| seat.player_id == turn.player)
            })
            .ok_or("missing actor")?;

        created
            .actor
            .action::<NlheAdapter>(
                folder,
                (
                    ActionContext {
                        room: snapshot.room,
                        revision: snapshot.revision,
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

        let pending = created.actor.snapshot::<NlheAdapter>(members[0]).await?;
        assert!(pending.settling && pending.view.last_result.is_none());
        let transferred = if take_before_shutdown {
            Some(
                fixture
                    .owner
                    .try_settlement()?
                    .ok_or("missing pending outcome")?,
            )
        } else {
            None
        };
        let still_pending = created.actor.snapshot::<NlheAdapter>(members[0]).await?;
        assert!(still_pending.settling && still_pending.view.last_result.is_none());
        assert!(created.actor.start(members[0]).await.is_err());
        let returned = fixture.owner.shutdown().await?;
        assert_eq!(returned.len(), usize::from(!take_before_shutdown));
        let request = transferred
            .as_ref()
            .or_else(|| returned.first())
            .ok_or("lost settlement")?;
        assert_eq!(
            request
                .outcome()
                .results()
                .iter()
                .map(|result| result.end_stack().value())
                .sum::<u64>(),
            4000
        );
        fixture.close().await?;
        drop(fixture);
    }
    Ok(())
}
