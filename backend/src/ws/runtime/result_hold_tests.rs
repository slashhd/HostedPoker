mod fixture;

use crate::protocol::{
    dto::views::Phase,
    errors::ProtocolError,
    events::{ChangeKind, CommandStatus, ServerMessage},
};
use fixture::{Fixture, Result, receive};
use serde_json::json;
use std::time::Duration;

#[tokio::test]
async fn result_hold_counts_each_dealt_member_once_and_requires_explicit_start() -> Result {
    let mut f = Fixture::new().await?;
    f.accept(0, json!({"type":"start"})).await?;
    f.join().await?;
    f.action(json!({"type":"fold"})).await?;
    let committed = f.completed(2).await?;
    let hold = committed
        .result_hold
        .as_ref()
        .ok_or("hold after durable commit")?;
    let hand = hold.hand_id;
    assert_eq!(u32::from(hold.required_votes), 2);
    assert_eq!(hold.voted_player_ids, []);
    assert_eq!(committed.showdown_reveals, []);
    assert_eq!(committed.recipient.own_cards, []);
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM completed_hands")
        .fetch_one(f.database.pool())
        .await?;
    assert_eq!(rows, 1);

    for (index, command, error) in [
        (0, json!({"type":"start"}), ProtocolError::IllegalAction {}),
        (
            2,
            json!({"type":"skip_result","handId":hand}),
            ProtocolError::Forbidden {},
        ),
        (
            0,
            json!({"type":"skip_result","handId":uuid::Uuid::nil().to_string()}),
            ProtocolError::StaleRevision {},
        ),
    ] {
        assert_eq!(
            f.command(index, command).await?.0,
            CommandStatus::Rejected { error }
        );
    }
    let vote = json!({"type":"skip_result","handId":hand});
    let first = f.command(0, vote.clone()).await?;
    assert_eq!(first.0, CommandStatus::Accepted {});
    let voted = first
        .2
        .ok_or("vote publication")?
        .result_hold
        .ok_or("one vote still holds")?;
    assert_eq!(voted.voted_player_ids, vec![f.player(0)?.into()]);
    let duplicate = f.command(0, vote.clone()).await?;
    assert_eq!(
        (duplicate.0, duplicate.1),
        (CommandStatus::Accepted {}, first.1)
    );
    assert!(duplicate.2.is_none());
    f.accept(1, json!({"type":"set_sit_out","sitOut":true}))
        .await?;
    f.accept(1, vote.clone()).await?;
    let released = f.snapshot(0).await?;
    assert!(released.result_hold.is_none());
    assert_eq!(released.hand_id, committed.hand_id);
    assert_eq!(released.last_result, committed.last_result);
    assert_eq!(released.phase, Phase::ResultDisplay {});
    assert!(released.turn.is_none());
    let started = f
        .accept(0, json!({"type":"start"}))
        .await?
        .ok_or("explicit start")?;
    assert_ne!(started.hand_id, committed.hand_id);
    assert_eq!(
        f.command(0, vote).await?.0,
        CommandStatus::Rejected {
            error: ProtocolError::StaleRevision {}
        }
    );
    f.close().await
}

#[tokio::test]
async fn result_hold_timer_republishes_at_custom_deadline_without_erasing_showdown() -> Result {
    let mut f = Fixture::new().await?;
    f.accept(0, json!({"type":"start"})).await?;
    f.join().await?;
    f.action(json!({"type":"all_in","paymentSelection":null}))
        .await?;
    f.action(json!({"type":"call","paymentSelection":null}))
        .await?;
    let committed = f.completed(2).await?;
    let hold = committed.result_hold.as_ref().ok_or("result hold")?;
    assert_eq!(committed.showdown_reveals.len(), 2);
    assert_eq!(committed.board.len(), 5);
    assert_eq!(committed.recipient.own_cards, []);
    assert!(hold.deadline.0.value() <= committed.server_time.0.value() + 37_000);
    assert!(hold.deadline.0.value() > committed.server_time.0.value() + 36_000);
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(36)).await;
    let before_deadline = f.snapshot(2).await?;
    assert_eq!(before_deadline.result_hold, committed.result_hold);
    assert_eq!(before_deadline.showdown_reveals, committed.showdown_reveals);
    tokio::time::advance(Duration::from_secs(1)).await;
    let ServerMessage::RoomUpdated {
        change_kind,
        snapshot,
        ..
    } = receive(f.deliveries.get(2).ok_or("observer")?).await?
    else {
        return Err("expiry must republish".into());
    };
    assert_eq!(change_kind, ChangeKind::StateChanged);
    assert_eq!(
        snapshot.revision.0.value(),
        committed.revision.0.value() + 1
    );
    assert!(snapshot.result_hold.is_none());
    assert!(snapshot.turn.is_none());
    assert_eq!(snapshot.hand_id, committed.hand_id);
    assert_eq!(snapshot.last_result, committed.last_result);
    assert_eq!(snapshot.showdown_reveals, committed.showdown_reveals);
    assert_eq!(snapshot.board, committed.board);
    tokio::time::resume();
    f.accept(0, json!({"type":"start"})).await?;
    f.close().await
}

#[tokio::test]
async fn result_hold_departure_removes_vote_and_rejoin_cannot_inherit_eligibility() -> Result {
    let mut f = Fixture::new().await?;
    f.join().await?;
    f.accept(0, json!({"type":"start"})).await?;
    f.join().await?;
    f.action(json!({"type":"fold"})).await?;
    f.action(json!({"type":"fold"})).await?;
    let committed = f.completed(3).await?;
    let hand = committed.result_hold.ok_or("hold")?.hand_id;
    let vote = json!({"type":"skip_result","handId":hand});
    f.accept(1, vote.clone()).await?;
    f.accept(1, json!({"type":"leave_room"})).await?;
    let after = f.snapshot(0).await?;
    let hold = after.result_hold.ok_or("remaining members hold")?;
    assert_eq!(u32::from(hold.required_votes), 2);
    assert_eq!(hold.voted_player_ids, []);
    assert!(
        after
            .seats
            .iter()
            .all(|seat| seat.player_id.0 != f.player(1).expect("player"))
    );
    assert!(
        f.deliveries
            .get(1)
            .ok_or("departed delivery")?
            .pop()
            .is_none()
    );
    f.rejoin(1).await?;
    assert_eq!(
        f.command(1, vote.clone()).await?.0,
        CommandStatus::Rejected {
            error: ProtocolError::Forbidden {}
        }
    );
    f.accept(0, vote).await?;
    f.accept(2, json!({"type":"leave_room"})).await?;
    let released = f.snapshot(0).await?;
    assert!(released.result_hold.is_none());
    assert!(released.turn.is_none());
    f.accept(0, json!({"type":"start"})).await?;
    f.close().await
}

#[tokio::test]
async fn result_hold_excludes_members_who_leave_before_commit() -> Result {
    let mut f = Fixture::new().await?;
    f.accept(0, json!({"type":"start"})).await?;
    f.join().await?;
    f.accept(1, json!({"type":"leave_room"})).await?;
    let committed = f.completed(2).await?;
    let hold = committed.result_hold.ok_or("hold")?;
    assert_eq!(u32::from(hold.required_votes), 1);
    assert_eq!(hold.voted_player_ids, []);
    let after = f
        .accept(0, json!({"type":"skip_result","handId":hold.hand_id}))
        .await?
        .ok_or("release")?;
    assert!(after.result_hold.is_none());
    assert_eq!(after.phase, Phase::ResultDisplay {});
    f.close().await
}
