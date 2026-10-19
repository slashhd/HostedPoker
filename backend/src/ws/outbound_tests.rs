use super::*;
use crate::protocol::{
    dto::{counts::V1, scalars::Revision, views::RoomSnapshot},
    events::{ChangeKind, CommandStatus},
    export::fixtures,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn snapshot(revision: u64) -> Result<RoomSnapshot, Box<dyn std::error::Error>> {
    let mut snapshot = fixtures()?
        .server
        .into_iter()
        .find_map(|message| match message {
            ServerMessage::RoomSnapshot { snapshot, .. } => Some(snapshot),
            ServerMessage::Welcome { .. }
            | ServerMessage::LobbySnapshot { .. }
            | ServerMessage::LobbyUpdated { .. }
            | ServerMessage::RoomUpdated { .. }
            | ServerMessage::CommandResult { .. }
            | ServerMessage::RoomClosed { .. }
            | ServerMessage::Error { .. } => None,
        })
        .ok_or("safe snapshot fixture")?;
    snapshot.revision = Revision(crate::engine::money::Revision::new(revision));
    Ok(snapshot)
}

fn update(
    revision: u64,
    change_kind: ChangeKind,
) -> Result<ServerMessage, Box<dyn std::error::Error>> {
    Ok(ServerMessage::RoomUpdated {
        protocol_version: V1,
        change_kind,
        snapshot: snapshot(revision)?,
    })
}

fn ack(revision: u64) -> ServerMessage {
    ServerMessage::CommandResult {
        protocol_version: V1,
        command_id: crate::engine::ids::CommandId::from_uuid(uuid::Uuid::from_u128(u128::from(
            revision,
        )))
        .into(),
        revision: crate::engine::money::Revision::new(revision).into(),
        status: CommandStatus::Accepted {},
    }
}

fn drain(queue: &mut OutboundQueue) -> Result<Vec<ServerMessage>, serde_json::Error> {
    std::iter::from_fn(|| queue.pop_front())
        .map(|text| serde_json::from_str(&text))
        .collect()
}

#[test]
fn completion_stays_before_replacing_ordinary_when_interleaved() -> TestResult {
    let mut queue = OutboundQueue::default();
    queue.try_push(&update(1, ChangeKind::StateChanged)?)?;
    let completion = update(2, ChangeKind::HandCompleted)?;
    queue.try_push(&completion)?;
    let newer = update(3, ChangeKind::StateChanged)?;

    let result = queue.try_push(&newer)?;

    assert_eq!(result, EnqueueOutcome::Coalesced);
    assert_eq!(drain(&mut queue)?, vec![completion, newer]);
    Ok(())
}

#[test]
fn acknowledgements_completion_and_next_start_remain_fifo_when_ordinary_replaced() -> TestResult {
    let mut queue = OutboundQueue::default();
    let critical = vec![
        ack(1),
        update(2, ChangeKind::HandCompleted)?,
        ack(2),
        update(3, ChangeKind::HandStarted)?,
        ack(3),
    ];
    queue.try_push(&update(0, ChangeKind::StateChanged)?)?;
    for message in &critical {
        queue.try_push(message)?;
    }
    let latest = update(4, ChangeKind::StateChanged)?;

    queue.try_push(&latest)?;

    assert_eq!(
        drain(&mut queue)?,
        critical.into_iter().chain([latest]).collect::<Vec<_>>()
    );
    Ok(())
}

#[test]
fn multiple_ordinary_updates_collapse_when_same_identity() -> TestResult {
    let mut queue = OutboundQueue::default();
    for revision in 1..100 {
        queue.try_push(&update(revision, ChangeKind::StateChanged)?)?;
    }

    let messages = drain(&mut queue)?;

    assert_eq!(messages, vec![update(99, ChangeKind::StateChanged)?]);
    Ok(())
}

#[test]
fn stale_and_equal_ordinary_keep_newer_when_pending() -> TestResult {
    let mut queue = OutboundQueue::default();
    let newest = update(10, ChangeKind::StateChanged)?;
    queue.try_push(&newest)?;
    queue.try_push(&ack(11))?;

    let messages = [
        update(10, ChangeKind::StateChanged)?,
        update(9, ChangeKind::StateChanged)?,
        update(0, ChangeKind::StateChanged)?,
    ];
    let results = messages.map(|message| queue.try_push(&message));

    for result in results {
        assert_eq!(result?, EnqueueOutcome::Stale);
    }
    assert_eq!(drain(&mut queue)?, vec![newest, ack(11)]);
    Ok(())
}

#[test]
fn foreign_room_and_incarnation_remain_separate_when_coalescing() -> TestResult {
    let mut queue = OutboundQueue::default();
    let base = snapshot(1)?;
    let foreign_room = RoomSnapshot {
        room_id: crate::engine::ids::RoomId::from_uuid(uuid::Uuid::from_u128(90)).into(),
        ..base.clone()
    };
    let foreign_incarnation = RoomSnapshot {
        incarnation_id: uuid::Uuid::from_u128(91).into(),
        ..base.clone()
    };
    let messages: Vec<_> = [base, foreign_room, foreign_incarnation]
        .into_iter()
        .map(|snapshot| ServerMessage::RoomUpdated {
            protocol_version: V1,
            change_kind: ChangeKind::StateChanged,
            snapshot,
        })
        .collect();
    for message in &messages {
        queue.try_push(message)?;
    }

    let actual = drain(&mut queue)?;

    assert_eq!(actual, messages);
    Ok(())
}

#[test]
fn critical_overflow_leaves_full_queue_unchanged_when_33rd_arrives() -> TestResult {
    let mut queue = OutboundQueue::default();
    let expected: Vec<_> = (0..32).map(ack).collect();
    for message in &expected {
        queue.try_push(message)?;
    }

    let result = queue.try_push(&ack(32));

    assert!(matches!(result, Err(OutboundError::CriticalOverflow)));
    assert_eq!(drain(&mut queue)?, expected);
    Ok(())
}

#[test]
fn ordinary_overflow_does_not_evict_critical_when_full() -> TestResult {
    let mut queue = OutboundQueue::default();
    for revision in 0..32 {
        queue.try_push(&ack(revision))?;
    }

    let result = queue.try_push(&update(1, ChangeKind::StateChanged)?);

    assert!(matches!(result, Err(OutboundError::OrdinaryOverflow)));
    assert_eq!(drain(&mut queue)?, (0..32).map(ack).collect::<Vec<_>>());
    Ok(())
}

#[test]
fn coalescing_succeeds_when_queue_at_capacity() -> TestResult {
    let mut queue = OutboundQueue::default();
    queue.try_push(&update(0, ChangeKind::StateChanged)?)?;
    for revision in 1..32 {
        queue.try_push(&ack(revision))?;
    }
    let latest = update(32, ChangeKind::StateChanged)?;

    let result = queue.try_push(&latest)?;

    assert_eq!(result, EnqueueOutcome::Coalesced);
    assert_eq!(
        drain(&mut queue)?,
        (1..32).map(ack).chain([latest]).collect::<Vec<_>>()
    );
    Ok(())
}

#[test]
fn explicit_snapshots_and_lobby_updates_remain_fifo_when_repeated() -> TestResult {
    let mut queue = OutboundQueue::default();
    let critical: Vec<_> = fixtures()?
        .server
        .into_iter()
        .filter(|message| {
            !matches!(
                message,
                ServerMessage::RoomUpdated {
                    change_kind: ChangeKind::StateChanged,
                    ..
                }
            )
        })
        .collect();
    let messages: Vec<_> = critical.iter().chain(&critical).cloned().collect();
    for message in &messages {
        queue.try_push(message)?;
    }

    let actual = drain(&mut queue)?;

    assert_eq!(actual, messages);
    Ok(())
}

#[test]
fn close_rejects_producers_but_drains_when_pending() -> TestResult {
    let mut queue = OutboundQueue::default();
    queue.try_push(&ack(1))?;

    queue.close();

    assert!(matches!(
        queue.try_push(&ack(2)),
        Err(OutboundError::Closed)
    ));
    assert_eq!(drain(&mut queue)?, vec![ack(1)]);
    assert!(queue.pop_front().is_none());
    queue.close();
    assert!(matches!(
        queue.try_push(&ack(3)),
        Err(OutboundError::Closed)
    ));
    Ok(())
}

#[path = "outbound_size_tests.rs"]
mod size;
