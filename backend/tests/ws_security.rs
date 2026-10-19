//! Real TCP WebSocket privacy and hostile-client gates.

#[path = "ws_security/backpressure.rs"]
mod backpressure;
#[path = "support/database.rs"]
mod database;
#[path = "ws_security/handshake.rs"]
mod handshake;
#[path = "ws_security/hostile.rs"]
mod hostile;
#[path = "ws_security/interruption.rs"]
mod interruption;
#[path = "ws_security/ordering.rs"]
mod ordering;
#[path = "ws_security/raw.rs"]
mod raw;
#[path = "support/rooms.rs"]
mod rooms;
#[path = "ws_security/support.rs"]
mod support;

use futures_util::SinkExt;
use openholdem_backend::{
    protocol::{
        errors::ProtocolError,
        events::{CommandStatus, ServerMessage},
    },
    ws::nlhe::NlheAdapter,
};
use support::{Harness, action, hello, receive, subscribe};

#[tokio::test]
async fn authenticated_hello_receives_only_authorized_projection() -> rooms::TestResult {
    let mut harness = Harness::new().await?;
    let mut owner = harness.connect(0).await?;
    let mut guest = harness.connect(1).await?;
    hello(&mut owner, &harness.tokens[0]).await?;
    hello(&mut guest, &harness.tokens[1]).await?;
    subscribe(&mut owner, harness.identity()).await?;
    subscribe(&mut guest, harness.identity()).await?;
    harness.actor.start(&harness.members[0]).await?;
    let owner_view = support::update(&mut owner).await?;
    let guest_view = support::update(&mut guest).await?;
    assert_eq!(owner_view.recipient.own_cards.len(), 2);
    assert_eq!(guest_view.recipient.own_cards.len(), 2);
    assert_ne!(
        owner_view.recipient.own_cards,
        guest_view.recipient.own_cards
    );
    assert!(owner_view.showdown_reveals.is_empty() && guest_view.showdown_reveals.is_empty());
    assert_eq!(
        owner_view.recipient.player_id.0,
        harness.members[0].seat()?.player_id
    );
    assert_eq!(
        guest_view.recipient.player_id.0,
        harness.members[1].seat()?.player_id
    );
    assert_ne!(owner_view.recipient.legal_actions.len(), 0);
    assert_eq!(guest_view.recipient.legal_actions.len(), 0);
    let wire = serde_json::to_value(&guest_view)?;
    for seat in wire
        .get("seats")
        .and_then(serde_json::Value::as_array)
        .ok_or("seats")?
    {
        assert!(seat.get("ownCards").is_none() && seat.get("holeCards").is_none());
    }
    action(&mut owner, &owner_view, "call").await?;
    let after = support::update(&mut owner).await?;
    assert_eq!(after.revision.0.value(), owner_view.revision.0.value() + 1);
    assert!(matches!(
        receive(&mut owner).await?,
        ServerMessage::CommandResult {
            status: CommandStatus::Accepted {},
            ..
        }
    ));
    let other = support::update(&mut guest).await?;
    assert_eq!(other.revision, after.revision);
    assert_ne!(other.recipient.legal_actions.len(), 0);
    action(&mut owner, &owner_view, "call").await?;
    assert!(matches!(
        receive(&mut owner).await?,
        ServerMessage::CommandResult {
            status: CommandStatus::Rejected {
                error: ProtocolError::StaleRevision {}
            },
            ..
        }
    ));
    let authoritative = harness
        .actor
        .snapshot::<NlheAdapter>(&harness.members[0])
        .await?;
    assert_eq!(authoritative.revision, after.revision.0);
    owner.close(None).await?;
    guest.close(None).await?;
    harness.close().await
}

#[tokio::test]
async fn bad_origin_expiry_oversize_and_backpressure_are_enforced() -> rooms::TestResult {
    let mut harness = Harness::new().await?;
    handshake::bad_origin(&harness).await?;
    let mut socket = harness.connect(0).await?;
    hello(&mut socket, &harness.tokens[0]).await?;
    socket
        .send(tokio_tungstenite::tungstenite::Message::Text(
            "x".repeat(16_385).into(),
        ))
        .await?;
    support::closed(&mut socket).await?;
    let mut live = harness.connect(1).await?;
    hello(&mut live, &harness.tokens[1]).await?;
    harness
        .clock
        .0
        .fetch_add(86_400, std::sync::atomic::Ordering::SeqCst);
    support::closed(&mut live).await?;
    harness.close().await?;
    drop(harness);
    ordering::slow_critical_ordering().await
}
