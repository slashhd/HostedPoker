use super::{
    rooms::TestResult,
    support::{self, Harness},
};
use openholdem_backend::{
    engine::nlhe::betting::Action,
    protocol::events::{ChangeKind, ServerMessage},
    ws::{
        commands::ActionContext,
        nlhe::{NlheAction, NlheAdapter},
    },
};

pub async fn slow_critical_ordering() -> TestResult {
    let mut harness = Harness::new().await?;
    let mut slow = harness.slow().await?;
    let mut fast = harness.connect(1).await?;
    support::hello(&mut slow, &harness.tokens[0]).await?;
    support::hello(&mut fast, &harness.tokens[1]).await?;
    support::subscribe(&mut slow, harness.identity()).await?;
    support::subscribe(&mut fast, harness.identity()).await?;
    harness.actor.start(&harness.members[0]).await?;
    support::update(&mut fast).await?;
    let snapshot = harness
        .actor
        .snapshot::<NlheAdapter>(&harness.members[0])
        .await?;
    let turn = snapshot.turn.ok_or("turn")?;
    harness
        .actor
        .action::<NlheAdapter>(
            &harness.members[0],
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
    support::update(&mut fast).await?;
    let pending = harness.settlements.recv().await.ok_or("settlement")?;
    let identity = pending.outcome().identity();
    assert!(pending.acknowledge(identity));
    let ServerMessage::RoomUpdated {
        change_kind,
        snapshot,
        ..
    } = support::receive(&mut fast).await?
    else {
        return Err("completion".into());
    };
    assert_eq!(change_kind, ChangeKind::HandCompleted);
    assert!(snapshot.last_result.is_some());
    harness.actor.start(&harness.members[0]).await?;
    support::update(&mut fast).await?;
    let mut critical = Vec::new();
    while critical.len() < 3 {
        let ServerMessage::RoomUpdated {
            change_kind,
            snapshot,
            ..
        } = support::receive(&mut slow).await?
        else {
            return Err("slow update".into());
        };
        if change_kind != ChangeKind::StateChanged {
            critical.push((change_kind, snapshot.revision.0.value()));
        }
    }
    assert_eq!(
        critical,
        vec![
            (ChangeKind::HandStarted, 1),
            (ChangeKind::HandCompleted, 3),
            (ChangeKind::HandStarted, 4)
        ]
    );
    harness.close().await
}

#[tokio::test]
async fn logout_closes_live_socket_and_reconnect_reauthorizes() -> TestResult {
    let mut harness = Harness::new().await?;
    let guest = harness.fixture.guest().await?;
    let mut request = harness.request(0)?;
    request.headers_mut().insert(
        "cookie",
        format!("__Host-openholdem={}", guest.expose()).parse()?,
    );
    let (mut socket, _) = tokio_tungstenite::connect_async(request.clone()).await?;
    support::hello(&mut socket, &guest).await?;
    harness
        .fixture
        .service
        .mutate(super::rooms::logout(&guest)?)
        .await?;
    support::closed(&mut socket).await?;
    assert!(tokio_tungstenite::connect_async(request).await.is_err());
    harness.close().await
}
