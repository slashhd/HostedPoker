//! Public native failure/retry proofs using real NLHE and authenticated membership.

#[path = "support/database.rs"]
mod database;
mod fake {
    pub use crate::backend::engine::nlhe::view::PlayerView as View;
}
#[path = "support/rooms.rs"]
mod rooms;
#[path = "settlement_failure_native/mod.rs"]
mod settlement_failure_native;
#[path = "support/actor_fixture.rs"]
mod support;

use openholdem_backend as backend;
use rooms::TestResult;
use settlement_failure_native::{Case, run};

#[tokio::test]
async fn explicit_failure_retries_identical_outcome_until_exact_success() -> TestResult {
    run(Case::RepeatedFailure).await
}

#[tokio::test]
async fn pause_requested_before_failure_survives_storage_resume() -> TestResult {
    run(Case::PauseBeforeFailure).await
}

#[tokio::test]
async fn pause_requested_during_failure_survives_storage_resume() -> TestResult {
    run(Case::PauseDuringFailure).await
}

#[tokio::test]
async fn prior_committed_result_survives_second_hand_failure_and_retry() -> TestResult {
    run(Case::PriorResult).await
}

#[tokio::test]
async fn unauthorized_retry_and_pending_controls_cannot_bypass_failure() -> TestResult {
    run(Case::Authorization).await
}
