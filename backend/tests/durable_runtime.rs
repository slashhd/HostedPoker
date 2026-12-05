//! Real SQLite receipts through runtime-owned settlement forwarding.

#[path = "durable_runtime/commit.rs"]
mod commit;
#[path = "support/database.rs"]
mod database;
#[path = "durable_runtime/fixture.rs"]
mod fixture;
#[path = "durable_runtime/hooks.rs"]
mod hooks;
#[path = "durable_runtime/pre_enqueue.rs"]
mod pre_enqueue;
#[path = "support/room_fixture.rs"]
mod rooms;
#[path = "durable_runtime/settlement.rs"]
mod settlement;
#[path = "durable_runtime/shutdown.rs"]
mod shutdown;
#[path = "../examples/support/socket_transport.rs"]
mod socket;
#[path = "support/close_wire.rs"]
mod wire;
