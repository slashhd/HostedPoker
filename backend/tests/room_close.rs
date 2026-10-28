//! Authenticated intentional close, terminal delivery and seat-release regressions.

#[path = "support/database.rs"]
mod database;
#[path = "support/close_deferred.rs"]
mod deferred;
#[path = "support/lobby_http.rs"]
mod http;
#[path = "support/close_immediate.rs"]
mod immediate;
#[path = "support/close_progress.rs"]
mod progress;
#[path = "support/rooms.rs"]
mod rooms;
#[path = "../examples/support/admin_socket.rs"]
mod socket;
#[path = "support/departure_fixture.rs"]
mod support;
#[path = "support/close_wire.rs"]
mod wire;

#[tokio::test]
async fn subscribed_close_preserves_terminal_and_releases_membership() -> rooms::TestResult {
    immediate::immediate(true).await
}

#[tokio::test]
async fn nonsubscribed_close_preserves_ack_without_implicit_subscription() -> rooms::TestResult {
    immediate::immediate(false).await
}

#[tokio::test]
async fn active_wire_close_waits_for_exact_completion_before_terminal() -> rooms::TestResult {
    deferred::exercise(false).await
}

#[tokio::test]
async fn settling_wire_close_waits_for_exact_completion_before_terminal() -> rooms::TestResult {
    deferred::exercise(true).await
}

#[tokio::test]
async fn deferred_close_publishes_context_for_other_principals_legal_wire_action()
-> rooms::TestResult {
    progress::exercise().await
}
