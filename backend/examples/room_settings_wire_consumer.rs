#![doc = "Standalone authenticated HTTP-created-room settings consumer."]
#[path = "../tests/support/database.rs"]
mod database;
#[path = "../tests/support/http_server.rs"]
mod http;
#[path = "../tests/support/room_fixture.rs"]
mod rooms;
#[path = "../tests/settings_wire/mod.rs"]
mod settings_wire;
#[path = "support/socket_transport.rs"]
mod socket;

#[tokio::main]
async fn main() -> rooms::TestResult {
    use settings_wire::Scenario;
    for scenario in [
        Scenario::Numeric,
        Scenario::Automatic,
        Scenario::Custom,
        Scenario::InvalidBounds,
        Scenario::NumericVisuals,
        Scenario::InvalidTemplate,
        Scenario::OtherSeat,
        Scenario::NonAdmin,
        Scenario::Foreign,
        Scenario::Malformed,
    ] {
        settings_wire::exercise(scenario).await?;
    }
    Ok(())
}
