#![doc = "Production settings commands over authenticated HTTP and WebSocket surfaces."]
#[path = "support/database.rs"]
mod database;
#[path = "support/http_server.rs"]
mod http;
#[path = "support/room_fixture.rs"]
mod rooms;
mod settings_wire;
#[path = "../examples/support/socket_transport.rs"]
mod socket;

#[tokio::test]
async fn http_created_room_accepts_numeric_wire_replacement() -> rooms::TestResult {
    settings_wire::exercise(settings_wire::Scenario::Numeric).await
}

#[tokio::test]
async fn automatic_wire_replacement_publishes_exact_inventory_and_lobby() -> rooms::TestResult {
    settings_wire::exercise(settings_wire::Scenario::Automatic).await
}
#[tokio::test]
async fn custom_wire_replacement_preserves_counts_and_fixed_bounds() -> rooms::TestResult {
    settings_wire::exercise(settings_wire::Scenario::Custom).await
}
#[tokio::test]
async fn invalid_bounds_are_correlated_without_mutation() -> rooms::TestResult {
    settings_wire::exercise(settings_wire::Scenario::InvalidBounds).await
}
#[tokio::test]
async fn numeric_visuals_are_correlated_without_mutation() -> rooms::TestResult {
    settings_wire::exercise(settings_wire::Scenario::NumericVisuals).await
}
#[tokio::test]
async fn invalid_custom_template_is_correlated_without_mutation() -> rooms::TestResult {
    settings_wire::exercise(settings_wire::Scenario::InvalidTemplate).await
}
#[tokio::test]
async fn second_seat_blocks_wire_settings_without_resetting_grants() -> rooms::TestResult {
    settings_wire::exercise(settings_wire::Scenario::OtherSeat).await
}
#[tokio::test]
async fn authenticated_nonadmin_cannot_replace_settings() -> rooms::TestResult {
    settings_wire::exercise(settings_wire::Scenario::NonAdmin).await
}
#[tokio::test]
async fn foreign_incarnation_is_not_an_admission_capability() -> rooms::TestResult {
    settings_wire::exercise(settings_wire::Scenario::Foreign).await
}
#[tokio::test]
async fn malformed_wire_envelopes_keep_invalid_message() -> rooms::TestResult {
    settings_wire::exercise(settings_wire::Scenario::Malformed).await
}
