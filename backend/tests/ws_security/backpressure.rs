use super::{
    rooms::TestResult,
    support::{self, Harness},
};
use futures_util::StreamExt;
use openholdem_backend::{
    engine::nlhe::betting::Action,
    protocol::events::{ChangeKind, ServerMessage},
    ws::{
        commands::ActionContext,
        nlhe::{NlheAction, NlheAdapter},
    },
};
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn slow_socket_overflow_does_not_disconnect_healthy_publication() -> TestResult {
    let mut harness = Harness::new().await?;
    let mut slow = harness.slow().await?;
    let mut fast = harness.connect(1).await?;
    support::hello(&mut slow, &harness.tokens[0]).await?;
    support::hello(&mut fast, &harness.tokens[1]).await?;
    support::subscribe(&mut slow, harness.identity()).await?;
    support::subscribe(&mut fast, harness.identity()).await?;

    for _ in 0..128 {
        harness.actor.start(&harness.members[0]).await?;
        let started = support::update(&mut fast).await?;
        let snapshot = harness
            .actor
            .snapshot::<NlheAdapter>(&harness.members[0])
            .await?;
        let turn = snapshot.turn.ok_or("turn")?;
        let member = harness
            .members
            .iter()
            .find(|member| {
                member
                    .seat()
                    .is_ok_and(|seat| seat.player_id == turn.player)
            })
            .ok_or("acting member")?;
        harness
            .actor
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
                        action: Action::Fold,
                        selection: None,
                    },
                ),
            )
            .await?;
        let settling = support::update(&mut fast).await?;
        assert!(settling.revision.0 > started.revision.0);
        let pending = harness.settlements.recv().await.ok_or("settlement")?;
        let identity = pending.outcome().identity();
        assert!(pending.acknowledge(identity));
        assert!(matches!(
            support::receive(&mut fast).await?,
            ServerMessage::RoomUpdated {
                change_kind: ChangeKind::HandCompleted,
                ..
            }
        ));
    }

    let drained = tokio::time::timeout(Duration::from_secs(7), async {
        let mut critical = Vec::new();
        while let Some(Ok(message)) = slow.next().await {
            match message {
                Message::Text(text) => {
                    if let ServerMessage::RoomUpdated {
                        change_kind,
                        snapshot,
                        ..
                    } = serde_json::from_str(text.as_str())?
                        && change_kind != ChangeKind::StateChanged
                    {
                        critical.push((change_kind, snapshot.revision.0.value()));
                    }
                }
                Message::Close(_) => break,
                Message::Ping(_) | Message::Pong(_) | Message::Binary(_) | Message::Frame(_) => {}
            }
        }
        Ok::<_, Box<dyn std::error::Error>>(critical)
    })
    .await??;
    assert!(
        drained.len() < 256,
        "slow client did not reach actual transport backpressure"
    );
    assert!(
        drained.len() >= 3,
        "slow client lost initial critical events"
    );
    for pair in drained.windows(2) {
        let [before, after] = pair else {
            return Err("critical pair".into());
        };
        assert!(before.1 < after.1);
        assert_ne!(before.0, after.0);
    }
    println!(
        "ASSERT 128 hands: healthy socket received 256 critical events; slow socket drained {} ordered critical events before closure",
        drained.len()
    );
    support::subscribe(&mut fast, harness.identity()).await?;
    harness.close().await
}
