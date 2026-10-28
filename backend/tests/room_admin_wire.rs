#![doc = "Authenticated administration through the real WebSocket transport."]

mod admin_wire;
#[path = "support/database.rs"]
mod database;
#[path = "support/http_server.rs"]
mod http;
#[path = "support/room_fixture.rs"]
mod rooms;
#[path = "../examples/support/socket_transport.rs"]
mod socket;
#[path = "support/departure_fixture.rs"]
mod support;
#[path = "support/close_wire.rs"]
mod wire;

#[tokio::test]
async fn authenticated_pause_blocks_start_until_separate_wire_resume() -> rooms::TestResult {
    admin_wire::exercise(admin_wire::Scenario::Between).await
}

#[tokio::test]
async fn subscribed_admin_receives_publication_before_control_ack() -> rooms::TestResult {
    admin_wire::exercise(admin_wire::Scenario::Subscribed).await
}

#[tokio::test]
async fn live_wire_pause_retains_exact_turn_deadline_until_matching_commit() -> rooms::TestResult {
    admin_wire::exercise(admin_wire::Scenario::Live).await
}

#[tokio::test]
async fn failed_wire_resume_retries_identical_outcome_without_unpausing() -> rooms::TestResult {
    admin_wire::exercise(admin_wire::Scenario::RetryPause).await
}

#[tokio::test]
async fn wire_retry_preserves_close_requested_before_failure() -> rooms::TestResult {
    admin_wire::exercise(admin_wire::Scenario::RetryCloseBefore).await
}

#[tokio::test]
async fn wire_retry_preserves_close_requested_after_failure() -> rooms::TestResult {
    admin_wire::exercise(admin_wire::Scenario::RetryCloseAfter).await
}

#[tokio::test]
async fn nonadmin_and_foreign_wire_controls_preserve_authoritative_state() -> rooms::TestResult {
    admin_wire::exercise(admin_wire::Scenario::Authority).await
}

#[tokio::test]
async fn expired_authenticated_wire_controls_preserve_actor_and_queue() -> rooms::TestResult {
    admin_wire::exercise(admin_wire::Scenario::Expiry).await
}

#[tokio::test]
async fn revoked_membership_cannot_administer_via_wire_or_native_handles() -> rooms::TestResult {
    admin_wire::exercise(admin_wire::Scenario::Revoked).await
}
