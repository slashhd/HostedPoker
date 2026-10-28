//! Real authenticated socket observations; native control, not wire Resume activation.

#[path = "../tests/support/database.rs"]
mod database;
#[path = "../tests/support/http_server.rs"]
mod http;
#[path = "../tests/support/room_fixture.rs"]
mod rooms;
#[path = "../tests/settlement_failure_wire/mod.rs"]
mod settlement_failure_wire;
#[path = "support/socket_transport.rs"]
mod socket;
#[path = "../tests/support/departure_fixture.rs"]
mod support;
#[path = "../tests/support/close_wire.rs"]
mod wire;

#[tokio::main(flavor = "current_thread")]
async fn main() -> rooms::TestResult {
    use settlement_failure_wire::{CloseTiming, exercise};
    exercise(CloseTiming::AfterCommit).await?;
    exercise(CloseTiming::BeforeFailure).await?;
    exercise(CloseTiming::AfterFailure).await
}
