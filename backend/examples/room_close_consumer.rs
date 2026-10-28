//! Authenticated Close wire consumer with native fences and owned resource cleanup.

#[path = "../tests/support/database.rs"]
mod database;
#[path = "../tests/support/close_deferred.rs"]
mod deferred;
#[path = "../tests/support/lobby_http.rs"]
mod http;
#[path = "../tests/support/close_immediate.rs"]
mod immediate;
#[path = "../tests/support/close_progress.rs"]
mod progress;
#[path = "../tests/support/rooms.rs"]
mod rooms;
#[path = "support/admin_socket.rs"]
mod socket;
#[path = "../tests/support/departure_fixture.rs"]
mod support;
#[path = "../tests/support/close_wire.rs"]
mod wire;

#[tokio::main]
async fn main() -> rooms::TestResult {
    immediate::immediate(true).await?;
    immediate::immediate(false).await?;
    deferred::exercise(false).await?;
    deferred::exercise(true).await?;
    progress::exercise().await
}
