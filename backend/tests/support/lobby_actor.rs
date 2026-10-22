use super::{
    http::{Http, Result},
    rooms,
};
use openholdem_backend::{
    engine::nlhe::betting::Action,
    protocol::dto::views::{Phase, RoomSummary},
    ws::{
        RoomHandle,
        actor::RoomActor,
        clock::TokioClock,
        commands::ActionContext,
        mailbox::ActorHandle,
        nlhe::{NlheAction, NlheAdapter, NlheGame},
    },
};
use std::sync::Arc;

#[tokio::test]
async fn independent_rooms_follow_current_actor_occupancy_and_real_phases() -> Result<()> {
    // Given two independent rooms, one attached to a real NLHE actor without WS transport.
    let mut http = Http::new().await?;
    let owner = http.fixture.guest().await?;
    let other_owner = http.fixture.guest().await?;
    let second = http.fixture.guest().await?;
    let late = http.fixture.guest().await?;
    let reader = http.fixture.guest().await?;
    let room = http
        .fixture
        .registry
        .create(http.fixture.context(&owner), rooms::creation("Playing", 6)?)
        .await?;
    let other = http
        .fixture
        .registry
        .create(
            http.fixture.context(&other_owner),
            rooms::creation("Independent", 2)?,
        )
        .await?;
    let joined = http
        .fixture
        .registry
        .join(
            http.fixture.context(&second),
            rooms::join(room.handle.identity()),
        )
        .await?;
    let (actor, handle, mut settlements) = RoomActor::attach(
        &room.handle,
        |settings, grants| NlheGame::new(settings, grants, None),
        Arc::new(TokioClock),
    )?;
    let mut tasks = tokio::task::JoinSet::new();
    tasks.spawn(actor.run());
    handle.start(&room.handle).await?;
    http.fixture
        .registry
        .join(
            http.fixture.context(&late),
            rooms::join(room.handle.identity()),
        )
        .await?;
    // When discovery observes the actor after a join during play and each betting street.
    for expected in [
        Phase::Preflop {},
        Phase::Flop {},
        Phase::Turn {},
        Phase::River {},
    ] {
        let snapshot = http.get(Some(&reader), "/api/v1/rooms").await?.snapshot()?;
        let summary = find(&snapshot.rooms, "Playing")?;
        assert_eq!(summary.room_id, room.handle.identity().room_id.into());
        // Then real progression and current occupancy are independent of the other room.
        assert_eq!(summary.phase, expected);
        assert_eq!(u32::from(summary.occupied_seats), 3);
        let independent = find(&snapshot.rooms, "Independent")?;
        assert_eq!(independent.room_id, other.handle.identity().room_id.into());
        assert_eq!(u32::from(independent.occupied_seats), 1);
        assert_eq!(u32::from(independent.settings.seats), 2);
        assert!(matches!(independent.phase, Phase::Waiting {}));
        round(
            &handle,
            (&room.handle, &joined.handle),
            matches!(expected, Phase::Preflop {}),
        )
        .await?;
    }
    let pending = http.get(Some(&reader), "/api/v1/rooms").await?.snapshot()?;
    assert!(matches!(
        find(&pending.rooms, "Playing")?.phase,
        Phase::Settling {}
    ));
    let settlement = settlements.recv().await.ok_or("settlement")?;
    let identity = settlement.outcome().identity();
    assert!(settlement.acknowledge(identity));
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        loop {
            let snapshot = handle.snapshot::<NlheAdapter>(&room.handle).await?;
            if !snapshot.settling {
                return Ok::<_, Box<dyn std::error::Error>>(());
            }
        }
    })
    .await??;
    let committed = http.get(Some(&reader), "/api/v1/rooms").await?.snapshot()?;
    assert!(matches!(
        find(&committed.rooms, "Playing")?.phase,
        Phase::ResultDisplay {}
    ));
    tasks.abort_all();
    while let Some(result) = tasks.join_next().await {
        assert!(result.is_err_and(|error| error.is_cancelled()));
    }
    let closed = http.get(Some(&reader), "/api/v1/rooms").await?.snapshot()?;
    assert!(matches!(
        find(&closed.rooms, "Playing")?.phase,
        Phase::Closed {}
    ));
    assert_eq!(u32::from(find(&closed.rooms, "Playing")?.occupied_seats), 0);
    http.close().await
}

async fn round(
    handle: &ActorHandle<NlheGame>,
    members: (&RoomHandle, &RoomHandle),
    preflop: bool,
) -> Result<()> {
    for _ in 0..2 {
        let snapshot = handle.snapshot::<NlheAdapter>(members.0).await?;
        let turn = snapshot.turn.ok_or("turn")?;
        let owner_acts = turn.player == members.0.seat()?.player_id;
        let member = if owner_acts { members.0 } else { members.1 };
        let action = if preflop && owner_acts {
            Action::Call
        } else {
            Action::Check
        };
        handle
            .action::<NlheAdapter>(
                member,
                (
                    ActionContext {
                        room: snapshot.room,
                        revision: snapshot.revision,
                        hand: turn.hand,
                        turn: turn.id,
                    },
                    NlheAction {
                        action,
                        selection: None,
                    },
                ),
            )
            .await?;
    }
    Ok(())
}

fn find<'a>(rooms: &'a [RoomSummary], name: &str) -> Result<&'a RoomSummary> {
    rooms
        .iter()
        .find(|room| room.name == name)
        .ok_or_else(|| "room summary".into())
}
