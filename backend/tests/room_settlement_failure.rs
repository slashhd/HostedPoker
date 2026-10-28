//! Authenticated observations of native settlement failure/retry and wire Close.

#[path = "support/database.rs"]
mod database;
#[path = "support/http_server.rs"]
mod http;
#[path = "support/room_fixture.rs"]
mod rooms;
mod settlement_failure_wire;
#[path = "../examples/support/socket_transport.rs"]
mod socket;
#[path = "support/departure_fixture.rs"]
mod support;
#[path = "support/close_wire.rs"]
mod wire;

use settlement_failure_wire::{CloseTiming, exercise};

#[tokio::test]
async fn failed_second_hand_preserves_prior_result_when_native_retry_is_observed_on_wire()
-> rooms::TestResult {
    exercise(CloseTiming::AfterCommit).await
}

#[tokio::test]
async fn close_intent_survives_when_failure_and_identical_retry_follow_wire_close()
-> rooms::TestResult {
    exercise(CloseTiming::BeforeFailure).await
}

#[tokio::test]
async fn failed_retry_remains_eligible_when_wire_close_follows_failure() -> rooms::TestResult {
    exercise(CloseTiming::AfterFailure).await
}
