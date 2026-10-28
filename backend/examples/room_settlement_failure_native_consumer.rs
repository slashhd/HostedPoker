//! Executable fixture-only native settlement failure/retry consumer.

#[path = "../tests/support/database.rs"]
mod database;
mod fake {
    pub use crate::backend::engine::nlhe::view::PlayerView as View;
}
#[path = "../tests/support/rooms.rs"]
mod rooms;
#[path = "../tests/settlement_failure_native/mod.rs"]
mod settlement_failure_native;
#[path = "../tests/support/actor_fixture.rs"]
mod support;

use openholdem_backend as backend;
use settlement_failure_native::{Case, run};

#[tokio::main]
async fn main() -> rooms::TestResult {
    run(Case::RepeatedFailure).await?;
    println!(
        "fixture-only native: explicit fail, identical retries, exact success once; no DB durability; cleanup complete"
    );
    run(Case::PauseBeforeFailure).await?;
    println!(
        "fixture-only native: pause before failure survives storage Resume; no DB durability; cleanup complete"
    );
    run(Case::PauseDuringFailure).await?;
    println!(
        "fixture-only native: pause during failure survives storage Resume; no DB durability; cleanup complete"
    );
    run(Case::PriorResult).await?;
    println!(
        "fixture-only native: prior result retained until second exact success; no DB durability; cleanup complete"
    );
    run(Case::Authorization).await?;
    println!(
        "fixture-only native: forbidden retry and pending controls mutation-free; no DB durability; cleanup complete"
    );
    Ok(())
}
