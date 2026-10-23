use super::{
    http::{Http, Result},
    rooms, wire,
};
use openholdem_backend::{
    engine::nlhe::betting::Action,
    protocol::dto::views::Phase,
    ws::{
        RoomHandle,
        commands::ActionContext,
        mailbox::ActorHandle,
        nlhe::{NlheAction, NlheAdapter, NlheGame},
    },
};

#[tokio::test]
async fn real_actor_streets_and_retirement_publish_only_changed_public_content() -> Result<()> {
    // Given a subscribed unseated observer and a runtime-owned two-player NLHE actor.
    let mut http = Http::new().await?;
    let owner = http.fixture.guest().await?;
    let guest = http.fixture.guest().await?;
    let reader = http.fixture.guest().await?;
    let created = http
        .rooms
        .create(http.fixture.context(&owner), rooms::creation("Streets", 6)?)
        .await?;
    let joined = http
        .rooms
        .join(
            http.fixture.context(&guest),
            rooms::join(created.admission.handle.identity()),
        )
        .await?;
    let mut socket = wire::connect(&http, &reader).await?;
    wire::hello(&mut socket, &reader).await?;
    wire::subscribe(&mut socket, 1).await?;
    let initial = wire::snapshot(&mut socket, true).await?;
    wire::ack(&mut socket, 1, initial.revision).await?;
    // When the real actor starts, progresses betting streets and retires under its owner.
    created.actor.start(&created.admission.handle).await?;
    assert_phase(&mut socket, Phase::Preflop {}).await?;
    act(
        &created.actor,
        (&created.admission.handle, &joined.handle),
        Action::Call,
    )
    .await?;
    assert!(
        tokio::time::timeout(
            std::time::Duration::from_millis(150),
            wire::receive(&mut socket)
        )
        .await
        .is_err()
    );
    act(
        &created.actor,
        (&created.admission.handle, &joined.handle),
        Action::Check,
    )
    .await?;
    assert_phase(&mut socket, Phase::Flop {}).await?;
    for expected in [Phase::Turn {}, Phase::River {}, Phase::Settling {}] {
        act(
            &created.actor,
            (&created.admission.handle, &joined.handle),
            Action::Check,
        )
        .await?;
        act(
            &created.actor,
            (&created.admission.handle, &joined.handle),
            Action::Check,
        )
        .await?;
        assert_phase(&mut socket, expected).await?;
    }
    // Then retirement removes the publication rather than keeping a stale occupied summary.
    let pending = http.retire_rooms().await?;
    assert_eq!(pending.len(), 1);
    assert_eq!(
        pending
            .first()
            .ok_or("missing pending settlement")?
            .outcome()
            .results()
            .iter()
            .map(|result| result.end_stack().value())
            .sum::<u64>(),
        4000
    );
    let mut retired = wire::snapshot(&mut socket, false).await?;
    if !retired.rooms.is_empty() {
        assert!(matches!(
            retired.rooms.first().ok_or("closed")?.phase,
            Phase::Closed {}
        ));
        retired = wire::snapshot(&mut socket, false).await?;
    }
    assert_eq!(retired.rooms.len(), 0);
    socket.close(None).await?;
    http.close().await
}

async fn assert_phase(socket: &mut wire::Socket, expected: Phase) -> Result<()> {
    let snapshot = wire::snapshot(socket, false).await?;
    assert_eq!(snapshot.rooms.first().ok_or("room")?.phase, expected);
    Ok(())
}

async fn act(
    actor: &ActorHandle<NlheGame>,
    members: (&RoomHandle, &RoomHandle),
    action: Action,
) -> Result<()> {
    let snapshot = actor.snapshot::<NlheAdapter>(members.0).await?;
    let turn = snapshot.turn.ok_or("turn")?;
    let member = if members.0.seat()?.player_id == turn.player {
        members.0
    } else {
        members.1
    };
    actor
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
    Ok(())
}
