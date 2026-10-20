//! Public-library producer consumed by the real TypeScript assembler test.
#[path = "support/lobby_parts.rs"]
mod support;

use openholdem_backend::{
    engine::money::Revision,
    protocol::{dto::rest::RestResponse, export::fixtures},
    ws::{
        lobby_parts::{LobbyBatch, LobbyEvent},
        outbound::{OutboundError, OutboundQueue},
    },
};

#[test]
fn rust_queue_exports_complete_large_revisions() -> Result<(), Box<dyn std::error::Error>> {
    let critical = fixtures()?
        .server
        .into_iter()
        .find(|message| {
            matches!(
                message,
                openholdem_backend::protocol::events::ServerMessage::CommandResult { .. }
            )
        })
        .ok_or("ack fixture")?;
    let mut cases = Vec::new();
    for name in ["x".repeat(64), "\u{1f600}".repeat(64), "\u{1}".repeat(64)] {
        for custom in [false, true] {
            let mut snapshot = support::lobby(&name, 128, custom)?;
            snapshot.revision = Revision::new(u64::MAX).into();
            let batch = LobbyBatch::new(&snapshot, LobbyEvent::Updated)?;
            let mut queue = OutboundQueue::default();
            for _ in 0..31 {
                queue.try_push(&critical)?;
            }

            assert!(matches!(
                queue.try_push_lobby(&batch),
                Err(OutboundError::CriticalOverflow)
            ));
            let preserved: Vec<_> = std::iter::from_fn(|| queue.pop_front()).collect();
            assert_eq!(preserved, vec![serde_json::to_string(&critical)?; 31]);
            queue.try_push_lobby(&batch)?;
            let frames: Vec<_> = std::iter::from_fn(|| queue.pop_front()).collect();
            assert!(frames.len() > 1);
            assert!(frames.iter().all(|frame| frame.len() <= 65_536));
            println!(
                "wire_bytes={:?}",
                frames.iter().map(String::len).collect::<Vec<_>>()
            );
            cases.push(serde_json::json!({
                "expected": RestResponse::Rooms {
                    protocol_version: openholdem_backend::protocol::dto::counts::V1,
                    snapshot,
                },
                "frames": frames,
                "preserved": preserved.len(),
            }));
        }
    }
    println!("TASK19A_WIRE={}", serde_json::to_string(&cases)?);
    Ok(())
}
