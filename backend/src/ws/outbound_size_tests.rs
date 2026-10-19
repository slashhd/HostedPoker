use super::*;

fn sized_message(bytes: usize) -> Result<ServerMessage, Box<dyn std::error::Error>> {
    let mut snapshot = snapshot(1)?;
    snapshot.settings.name.clear();
    let mut message = ServerMessage::RoomSnapshot {
        protocol_version: V1,
        snapshot,
    };
    let overhead = serde_json::to_vec(&message)?.len();
    if let ServerMessage::RoomSnapshot { snapshot, .. } = &mut message {
        snapshot.settings.name =
            "x".repeat(bytes.checked_sub(overhead).ok_or("size below overhead")?);
    }
    Ok(message)
}

#[test]
fn exact_byte_limit_is_accepted_when_serialized() -> TestResult {
    let mut queue = OutboundQueue::default();
    let message = sized_message(65_536)?;

    queue.try_push(&message)?;

    let wire = queue.pop_front().ok_or("missing output")?;
    assert_eq!(wire.len(), 65_536);
    assert_eq!(serde_json::from_str::<ServerMessage>(&wire)?, message);
    Ok(())
}

#[test]
fn oversize_is_rejected_without_changing_queue_when_one_byte_above_limit() -> TestResult {
    let mut queue = OutboundQueue::default();
    queue.try_push(&ack(1))?;
    let oversized = sized_message(65_537)?;

    let result = queue.try_push(&oversized);

    assert!(matches!(result, Err(OutboundError::Oversized)));
    assert_eq!(drain(&mut queue)?, vec![ack(1)]);
    Ok(())
}

#[test]
fn utf8_and_json_escapes_count_as_bytes_when_checking_limit() -> TestResult {
    for name in ["\u{00e9}".repeat(33_000), "\n".repeat(33_000)] {
        let mut queue = OutboundQueue::default();
        let mut snapshot = snapshot(1)?;
        snapshot.settings.name = name;
        let message = ServerMessage::RoomSnapshot {
            protocol_version: V1,
            snapshot,
        };
        assert!(serde_json::to_vec(&message)?.len() > 65_536);

        let result = queue.try_push(&message);

        assert!(matches!(result, Err(OutboundError::Oversized)));
        assert!(queue.pop_front().is_none());
    }
    Ok(())
}

#[test]
fn oversize_replacement_keeps_pending_ordinary_when_newer() -> TestResult {
    let mut queue = OutboundQueue::default();
    let original = update(0, ChangeKind::StateChanged)?;
    queue.try_push(&original)?;
    let mut snapshot = snapshot(1)?;
    snapshot.settings.name = "x".repeat(65_536);
    let oversized = ServerMessage::RoomUpdated {
        protocol_version: V1,
        change_kind: ChangeKind::StateChanged,
        snapshot,
    };

    let result = queue.try_push(&oversized);

    assert!(matches!(result, Err(OutboundError::Oversized)));
    assert_eq!(drain(&mut queue)?, vec![original]);
    Ok(())
}

#[test]
fn oversized_stale_update_is_rejected_when_newer_snapshot_pending() -> TestResult {
    let mut queue = OutboundQueue::default();
    let original = update(2, ChangeKind::StateChanged)?;
    queue.try_push(&original)?;
    let mut snapshot = snapshot(1)?;
    snapshot.settings.name = "x".repeat(65_536);
    let oversized = ServerMessage::RoomUpdated {
        protocol_version: V1,
        change_kind: ChangeKind::StateChanged,
        snapshot,
    };

    let result = queue.try_push(&oversized);

    assert!(matches!(result, Err(OutboundError::Oversized)));
    assert_eq!(drain(&mut queue)?, vec![original]);
    Ok(())
}

#[test]
fn below_byte_limit_is_accepted_when_one_byte_below_limit() -> TestResult {
    let mut queue = OutboundQueue::default();
    let message = sized_message(65_535)?;

    queue.try_push(&message)?;

    let wire = queue.pop_front().ok_or("missing output")?;
    assert_eq!(wire.len(), 65_535);
    assert_eq!(serde_json::from_str::<ServerMessage>(&wire)?, message);
    Ok(())
}

#[test]
fn drained_queue_can_be_reused_when_previously_full() -> TestResult {
    let mut queue = OutboundQueue::default();
    for revision in 0..32 {
        queue.try_push(&ack(revision))?;
    }
    let drained = drain(&mut queue)?;
    assert_eq!(drained.len(), 32);
    let next = ack(33);

    queue.try_push(&next)?;

    assert_eq!(drain(&mut queue)?, vec![next]);
    Ok(())
}
