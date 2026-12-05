use super::{
    settings_test_probe::{Fault, Probe, Stage},
    settings_wire_fixture::{BOUND, Fixture, Result},
};
use futures_util::FutureExt;
use std::panic::AssertUnwindSafe;

#[derive(Clone, Copy, Debug)]
pub(super) enum Case {
    CloseRebind,
    BusyReads,
    Join,
    Disconnect,
    Drop,
    Shutdown,
    BeforeGate,
    AfterSend,
    StartFault,
    PrepareFault,
    Panic,
    SenderLoss,
    Revoke,
    GlobalBudget,
    DeferredClose,
    Capacity,
    ShutdownBeforeGate,
    ShutdownAfterSend,
    Queued,
    SeparateRequester,
}

static CUSTOM: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[path = "membership_retirement_tests.rs"]
mod membership_retirement_tests;

#[derive(Clone, Copy)]
enum Scenario {
    Existing(Case),
    SitOut,
}

pub(super) async fn exercise(case: Case) -> Result {
    exercise_scenario(Scenario::Existing(case)).await
}

const fn preparation(scenario: Scenario) -> (Stage, Fault) {
    let stage = match scenario {
        Scenario::SitOut => Stage::Solver,
        Scenario::Existing(case) => match case {
            Case::Queued => Stage::Queued,
            Case::BeforeGate | Case::ShutdownBeforeGate | Case::Capacity => Stage::BeforeGate,
            Case::AfterSend | Case::ShutdownAfterSend => Stage::AfterSend,
            Case::CloseRebind
            | Case::BusyReads
            | Case::Join
            | Case::Disconnect
            | Case::Drop
            | Case::Shutdown
            | Case::StartFault
            | Case::PrepareFault
            | Case::Panic
            | Case::SenderLoss
            | Case::Revoke
            | Case::GlobalBudget
            | Case::DeferredClose
            | Case::SeparateRequester => Stage::Solver,
        },
    };
    let fault = match scenario {
        Scenario::SitOut => Fault::None,
        Scenario::Existing(case) => match case {
            Case::StartFault => Fault::Start,
            Case::PrepareFault => Fault::Failure,
            Case::Panic => Fault::Panic,
            Case::SenderLoss => Fault::SenderLoss,
            Case::CloseRebind
            | Case::BusyReads
            | Case::Join
            | Case::Disconnect
            | Case::Drop
            | Case::Shutdown
            | Case::BeforeGate
            | Case::AfterSend
            | Case::Revoke
            | Case::GlobalBudget
            | Case::DeferredClose
            | Case::Capacity
            | Case::ShutdownBeforeGate
            | Case::ShutdownAfterSend
            | Case::Queued
            | Case::SeparateRequester => Fault::None,
        },
    };
    (stage, fault)
}

async fn exercise_scenario(scenario: Scenario) -> Result {
    let _custom = CUSTOM.lock().await;
    let (stage, fault) = preparation(scenario);
    let probe = Probe::new(stage, fault);
    let mut fixture = Fixture::new(probe).await?;
    let result = tokio::time::timeout(
        BOUND * 4,
        AssertUnwindSafe(async {
            match scenario {
                Scenario::SitOut => super::settings_wire_races::sit_out(&mut fixture).await,
                Scenario::Existing(case) => match case {
                    Case::SeparateRequester => {
                        super::settings_wire_lifetime::separate_requester(&mut fixture).await
                    }
                    Case::Queued => super::settings_jobs_tests::queued(&mut fixture).await,
                    Case::Capacity => super::settings_jobs_tests::capacity(&fixture).await,
                    Case::Revoke => super::settings_wire_lifetime::revoked(&mut fixture).await,
                    Case::GlobalBudget => {
                        super::settings_jobs_tests::global_budget(&mut fixture).await
                    }
                    Case::DeferredClose => {
                        super::settings_deferred_close_race::deferred_close(&mut fixture).await
                    }
                    Case::CloseRebind => {
                        super::settings_wire_races::close_rebind(&mut fixture).await
                    }
                    Case::BusyReads => super::settings_wire_races::busy_reads(&mut fixture).await,
                    Case::Join => super::settings_wire_races::join(&mut fixture).await,
                    Case::Disconnect => {
                        super::settings_wire_lifetime::disconnect(&mut fixture).await
                    }
                    Case::Drop
                    | Case::Shutdown
                    | Case::BeforeGate
                    | Case::AfterSend
                    | Case::ShutdownBeforeGate
                    | Case::ShutdownAfterSend => {
                        super::settings_jobs_tests::stop(&mut fixture, case).await
                    }
                    Case::StartFault | Case::PrepareFault | Case::Panic | Case::SenderLoss => {
                        super::settings_wire_lifetime::fault(&mut fixture, case).await
                    }
                },
            }
        })
        .catch_unwind(),
    )
    .await;
    let result =
        result.map(|caught| caught.map(|result| result.map_err(|error| error.to_string())));
    let cleanup = fixture.finish().await;
    assert_eq!(fixture.registry.jobs.available_permits(), 128);
    drop(fixture);
    match result {
        Ok(Ok(result)) => {
            result?;
            cleanup?;
            Ok(())
        }
        Ok(Err(payload)) => {
            drop(cleanup);
            std::panic::resume_unwind(payload)
        }
        Err(error) => {
            cleanup?;
            Err(error.into())
        }
    }
}

#[tokio::test]
async fn sit_out_overtakes_held_custom_preparation_and_survives_final_swap() -> Result {
    exercise_scenario(Scenario::SitOut).await
}

#[tokio::test]
async fn nonsubscribed_settings_requester_is_not_added_to_close_terminal_recipients() -> Result {
    exercise(Case::SeparateRequester).await
}

#[tokio::test]
async fn queued_production_registration_is_rejected_before_terminal_without_starting_worker()
-> Result {
    exercise(Case::Queued).await
}

#[tokio::test]
async fn production_dispatch_owns_exactly_128_gated_workers_and_reclaims_every_job() -> Result {
    exercise(Case::Capacity).await
}
#[tokio::test]
async fn runtime_shutdown_joins_before_gate_without_late_application() -> Result {
    exercise(Case::ShutdownBeforeGate).await
}
#[tokio::test]
async fn runtime_shutdown_joins_after_send_before_actor_completion() -> Result {
    exercise(Case::ShutdownAfterSend).await
}

#[tokio::test]
async fn revoked_session_before_final_completion_never_mutates_or_delivers_protected_state()
-> Result {
    exercise(Case::Revoke).await
}
#[tokio::test]
async fn global_128_job_saturation_is_failfast_without_worker_admission() -> Result {
    exercise(Case::GlobalBudget).await
}
#[tokio::test]
async fn deferred_close_rejects_at_current_revision_without_predicting_terminal_revision() -> Result
{
    exercise(Case::DeferredClose).await
}

#[tokio::test]
async fn held_solver_close_rejects_before_terminal_and_new_binding_survives_late_result() -> Result
{
    exercise(Case::CloseRebind).await
}
#[tokio::test]
async fn held_solver_preserves_reader_snapshot_heartbeat_and_failfast_room_budget() -> Result {
    exercise(Case::BusyReads).await
}
#[tokio::test]
async fn join_overtakes_preparation_and_final_recheck_preserves_both_grants() -> Result {
    exercise(Case::Join).await
}
#[tokio::test]
async fn admitted_disconnected_command_remains_logical_work() -> Result {
    exercise(Case::Disconnect).await
}
#[tokio::test]
async fn runtime_drop_joins_held_solver_without_pinning_state() -> Result {
    exercise(Case::Drop).await
}
#[tokio::test]
async fn runtime_shutdown_joins_held_solver() -> Result {
    exercise(Case::Shutdown).await
}
#[tokio::test]
async fn runtime_drop_wakes_and_joins_before_start_gate() -> Result {
    exercise(Case::BeforeGate).await
}
#[tokio::test]
async fn runtime_drop_joins_worker_after_candidate_send() -> Result {
    exercise(Case::AfterSend).await
}
#[tokio::test]
async fn worker_start_failure_is_correlated_internal() -> Result {
    exercise(Case::StartFault).await
}
#[tokio::test]
async fn typed_worker_failure_is_correlated_invalid_settings() -> Result {
    exercise(Case::PrepareFault).await
}
#[tokio::test]
async fn worker_panic_is_correlated_internal_and_joined() -> Result {
    exercise(Case::Panic).await
}
#[tokio::test]
async fn worker_sender_loss_is_correlated_internal() -> Result {
    exercise(Case::SenderLoss).await
}
