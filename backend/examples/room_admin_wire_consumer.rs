#![doc = "Standalone authenticated wire administration fulfillment consumer."]

#[path = "../tests/admin_wire/mod.rs"]
mod admin_wire;
#[path = "../tests/support/database.rs"]
mod database;
#[path = "../tests/support/http_server.rs"]
mod http;
#[path = "../tests/support/room_fixture.rs"]
mod rooms;
#[path = "support/socket_transport.rs"]
mod socket;
#[path = "../tests/support/departure_fixture.rs"]
mod support;
#[path = "../tests/support/close_wire.rs"]
mod wire;

#[tokio::main(flavor = "current_thread")]
async fn main() -> rooms::TestResult {
    use admin_wire::{Scenario, exercise};
    for scenario in [
        Scenario::Between,
        Scenario::Subscribed,
        Scenario::Live,
        Scenario::RetryPause,
        Scenario::RetryCloseBefore,
        Scenario::RetryCloseAfter,
        Scenario::Authority,
        Scenario::Expiry,
        Scenario::Revoked,
    ] {
        exercise(scenario).await?;
    }
    Ok(())
}
