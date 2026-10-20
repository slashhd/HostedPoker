//! Multipart integrity and FIFO regression coverage.
#[path = "support/lobby_parts.rs"]
mod support;
use openholdem_backend::{
    engine::money::Revision,
    protocol::{
        dto::{counts::V1, lobby::LobbyPart},
        events::{ChangeKind, ServerMessage},
        export::fixtures,
    },
    ws::{
        lobby_parts::{LobbyBatch, LobbyEvent},
        outbound::{OutboundError, OutboundQueue},
    },
};
use support::lobby;
type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn all_supported_shapes_round_trip_without_losing_rooms() -> TestResult {
    for count in [0, 1, 128] {
        for name in ["x".repeat(64), "\u{1f600}".repeat(64), "\u{1}".repeat(64)] {
            for custom in [false, true] {
                for revision in [0, u64::MAX] {
                    let mut snapshot = lobby(&name, count, custom)?;
                    snapshot.revision = Revision::new(revision).into();
                    for event in [LobbyEvent::Snapshot, LobbyEvent::Updated] {
                        let batch = LobbyBatch::new(&snapshot, event)?;
                        assert_ne!(batch.messages(), []);
                        assert!(batch.messages().len() <= 32);
                        let mut actual = Vec::new();
                        for (index, message) in batch.messages().iter().enumerate() {
                            let bytes = serde_json::to_vec(message)?;
                            assert!(bytes.len() <= 65_536);
                            let decoded: ServerMessage = serde_json::from_slice(&bytes)?;
                            let (ServerMessage::LobbySnapshot { part, .. }
                            | ServerMessage::LobbyUpdated { part, .. }) = decoded
                            else {
                                return Err("not a lobby part".into());
                            };
                            assert_eq!(u32::from(part.part_index), u32::try_from(index)?);
                            assert_eq!(
                                u32::from(part.part_count),
                                u32::try_from(batch.messages().len())?
                            );
                            assert_eq!(u32::from(part.total_rooms), count);
                            assert_eq!(part.revision, snapshot.revision);
                            actual.extend(part.rooms);
                        }
                        assert_eq!(actual, snapshot.rooms);
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
fn invalid_source_sets_fail_closed() -> TestResult {
    let mut duplicate = lobby("Room", 2, false)?;
    duplicate.rooms = vec![duplicate.rooms.first().ok_or("room")?.clone(); 2];
    assert!(matches!(
        LobbyBatch::new(&duplicate, LobbyEvent::Snapshot),
        Err(OutboundError::InvalidLobby)
    ));
    let mut excess = lobby("Room", 128, false)?;
    excess
        .rooms
        .push(excess.rooms.first().ok_or("room")?.clone());
    assert!(matches!(
        LobbyBatch::new(&excess, LobbyEvent::Snapshot),
        Err(OutboundError::InvalidLobby)
    ));
    let mut oversized = lobby("Room", 1, false)?;
    oversized.rooms.first_mut().ok_or("room")?.name = "x".repeat(65_536);
    assert!(matches!(
        LobbyBatch::new(&oversized, LobbyEvent::Snapshot),
        Err(OutboundError::Oversized)
    ));
    Ok(())
}

#[test]
fn critical_fifo_survives_batches_and_closed_admission() -> TestResult {
    let critical: Vec<_> = fixtures()?
        .server
        .into_iter()
        .filter(|event| {
            matches!(
                event,
                ServerMessage::CommandResult { .. }
                    | ServerMessage::RoomUpdated {
                        change_kind: ChangeKind::HandCompleted | ChangeKind::HandStarted,
                        ..
                    }
            )
        })
        .collect();
    let batch = LobbyBatch::new(
        &lobby(&"\u{1f600}".repeat(64), 128, true)?,
        LobbyEvent::Updated,
    )?;
    let mut queue = OutboundQueue::default();
    let mut expected = critical.clone();
    for event in &critical {
        queue.try_push(event)?;
    }
    queue.try_push_lobby(&batch)?;
    expected.extend_from_slice(batch.messages());
    for event in &critical {
        queue.try_push(event)?;
    }
    expected.extend(critical);
    queue.close();
    assert!(matches!(
        queue.try_push_lobby(&batch),
        Err(OutboundError::Closed)
    ));
    let actual = std::iter::from_fn(|| queue.pop_front())
        .map(|text| serde_json::from_str::<ServerMessage>(&text))
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(actual, expected);
    Ok(())
}

#[test]
fn exact_serialized_part_boundary_is_enforced() -> TestResult {
    for size in [65_535, 65_536, 65_537] {
        let mut part = LobbyPart {
            revision: Revision::new(0).into(),
            part_index: 0.try_into()?,
            part_count: 1.try_into()?,
            total_rooms: 1.try_into()?,
            rooms: lobby("x", 1, false)?.rooms,
        };
        part.rooms.first_mut().ok_or("room")?.name.clear();
        let overhead = serde_json::to_vec(&ServerMessage::LobbySnapshot {
            protocol_version: V1,
            part: part.clone(),
        })?
        .len();
        part.rooms.first_mut().ok_or("room")?.name = "x".repeat(size - overhead);
        let event = ServerMessage::LobbySnapshot {
            protocol_version: V1,
            part,
        };
        assert_eq!(serde_json::to_vec(&event)?.len(), size);
        let mut queue = OutboundQueue::default();
        let result = queue.try_push(&event);
        if size <= 65_536 {
            result?;
            assert_eq!(queue.pop_front().ok_or("frame")?.len(), size);
        } else {
            assert!(matches!(result, Err(OutboundError::Oversized)));
            assert!(queue.pop_front().is_none());
        }
    }
    Ok(())
}

#[test]
fn malformed_part_scalars_and_unknown_fields_are_rejected() -> TestResult {
    let batch = LobbyBatch::new(&lobby("Room", 0, false)?, LobbyEvent::Snapshot)?;
    let original = serde_json::to_value(batch.messages().first().ok_or("part")?)?;
    for (field, value) in [
        ("partIndex", serde_json::json!(128)),
        ("partCount", serde_json::json!(0)),
        ("totalRooms", serde_json::json!(129)),
        ("privateCards", serde_json::json!([])),
    ] {
        let mut invalid = original.clone();
        invalid
            .get_mut("part")
            .and_then(serde_json::Value::as_object_mut)
            .ok_or("part")?
            .insert(field.into(), value);
        assert!(serde_json::from_value::<ServerMessage>(invalid).is_err());
    }
    let mut invalid = original;
    let room = lobby("Room", 1, false)?.rooms.pop().ok_or("room")?;
    invalid
        .get_mut("part")
        .and_then(serde_json::Value::as_object_mut)
        .ok_or("part")?
        .insert("rooms".into(), serde_json::to_value(vec![room; 129])?);
    assert!(serde_json::from_value::<ServerMessage>(invalid).is_err());
    Ok(())
}
