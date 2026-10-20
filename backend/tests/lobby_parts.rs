//! Complete lobby delivery at the documented room and transport bounds.
use openholdem_backend::{
    protocol::{events::ServerMessage, export::fixtures},
    ws::{
        lobby_parts::{LobbyBatch, LobbyEvent},
        outbound::OutboundQueue,
    },
};

type TestResult = Result<(), Box<dyn std::error::Error>>;
#[path = "support/lobby_parts.rs"]
mod support;
use support::lobby;

#[test]
fn complete_large_lobby_fits_bounded_delivery() -> TestResult {
    for name in ["x".repeat(64), "\u{1f600}".repeat(64)] {
        let snapshot = lobby(&name, 128, false)?;
        let batch = LobbyBatch::new(&snapshot, LobbyEvent::Snapshot)?;
        let mut queue = OutboundQueue::default();
        queue.try_push_lobby(&batch)?;
        let mut rooms = Vec::new();
        while let Some(text) = queue.pop_front() {
            println!("part_bytes={}", text.len());
            assert!(text.len() <= 65_536);
            match serde_json::from_str(&text)? {
                ServerMessage::LobbySnapshot { part, .. } => rooms.extend(part.rooms),
                _ => return Err("wrong event".into()),
            }
        }
        assert_eq!(rooms, snapshot.rooms);
    }
    Ok(())
}

#[test]
fn failed_lobby_set_leaves_queue_unchanged() -> TestResult {
    let message = fixtures()?
        .server
        .into_iter()
        .next()
        .ok_or("welcome fixture")?;
    let encoded = serde_json::to_string(&message)?;
    let mut queue = OutboundQueue::default();
    for _ in 0..31 {
        queue.try_push(&message)?;
    }
    let batch = LobbyBatch::new(&lobby(&"x".repeat(64), 128, false)?, LobbyEvent::Updated)?;
    let result = queue.try_push_lobby(&batch);
    assert!(result.is_err());
    let drained: Vec<_> = std::iter::from_fn(|| queue.pop_front()).collect();
    assert_eq!(drained, vec![encoded; 31]);
    Ok(())
}

#[test]
fn exact_queue_capacity_admits_whole_set_or_changes_nothing() -> TestResult {
    let message = fixtures()?
        .server
        .into_iter()
        .next()
        .ok_or("welcome fixture")?;
    let batch = LobbyBatch::new(&lobby(&"x".repeat(64), 128, false)?, LobbyEvent::Updated)?;
    let free = batch.messages().len();
    for occupied in [32 - free, 32] {
        let mut queue = OutboundQueue::default();
        for _ in 0..occupied {
            queue.try_push(&message)?;
        }
        let result = queue.try_push_lobby(&batch);
        let mut expected = vec![message.clone(); occupied];
        if occupied == 32 {
            assert!(result.is_err());
        } else {
            result?;
            expected.extend_from_slice(batch.messages());
        }
        let actual = std::iter::from_fn(|| queue.pop_front())
            .map(|text| serde_json::from_str::<ServerMessage>(&text))
            .collect::<Result<Vec<_>, _>>()?;
        assert_eq!(actual, expected);
    }
    Ok(())
}

#[test]
fn source_mutation_cannot_change_a_prepared_revision() -> TestResult {
    let mut source = lobby(&"x".repeat(64), 128, true)?;
    let expected = source.clone();
    let batch = LobbyBatch::new(&source, LobbyEvent::Snapshot)?;

    source.rooms.clear();
    source.revision = openholdem_backend::engine::money::Revision::new(1).into();

    let mut actual = Vec::new();
    for message in batch.messages() {
        let ServerMessage::LobbySnapshot { part, .. } = message else {
            return Err("wrong event".into());
        };
        assert_eq!(part.revision, expected.revision);
        actual.extend_from_slice(&part.rooms);
    }
    assert_eq!(actual, expected.rooms);
    Ok(())
}
