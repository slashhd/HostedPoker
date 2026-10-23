# Task20b1 Parent Gate

Scope: coherent settings-authority/publication migration only, no settings replacement path. Basef4a3524,MAIN. Parent read all11changed Rust paths including the new `backend/src/ws/lobby/tests.rs`, plus implementation evidence/design. Source frozen for independent review.

## Scenarios And Actual Results

| Scenario | Parent invocation | Result |
| --- | --- | --- |
| Existing behavior and held-observation coherency | `rtk cargo test --locked --manifest-path backend/Cargo.toml` | exit0,384passed/56suites/141.72s; includes new old-observation/new-publication regression |
| Exact coherency filter | `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --lib ws::lobby::tests::held_observation_encodes_original_settings_when_publication_has_advanced -- --exact --nocapture` | exit0,1passed/53filtered/0.04s,zeroignored |
| Pause/settlement-safe phase and authority through real WS | `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_admin_consumer` | exit0; unauthorized denial, immediate pause/start barrier, unchanged live turn, pending resume denial, exact trusted receipt then paused, WS/lobby phases agree; explicit socket/server/actor/seat/auth/DB teardown |
| Shared HTTP/actor/lobby admission regression | `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_http_consumer` | exit0,process39076;create200,forgedCSRF403,IDjoin200,same observer seats1then2,value4000,regrantfalse; existing cleanup completed without warnings |
| Startup-owned actor lifetime | `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example runtime_consumer` | exit0,process26648;two real seats,NLHEhandstarted,shutdownjoinsactor and invalidates public destination |
| Exact transport/chip/frontend regressions | `rtk proxy npm.cmd --prefix frontend run test` | exit0,239tests/10files/18.84s,actualRustchip and128roomframe producers included |
| Formatting | `rtk cargo fmt --manifest-path backend/Cargo.toml --all -- --check` | exit0 |
| All-target Clippy | `rtk cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets -- -D warnings` | exit0,noissues |
| Locked build | `rtk cargo build --locked --manifest-path backend/Cargo.toml` | exit0,1.17s |
| Whitespace and scoped changes | Dynamic-executable prefixed read-only `diff --check`, `diff --stat -- backend`, `status --short -- backend frontend e2e` | tracked diff check exit0; exactly10modifiedwsfiles+newlobbytestmodule, no frontend/e2e changes |
| Changed-file LSP | `lsp_diagnostics` on all11changedRustpaths | all daemon/MCPtimeouts; UNVERIFIED,compiler/Clippy fallback only |

## Boundaries And Cleanup

No parent test/server process remains. Three independently invoked consumers returned through their existing socket/server/actor/runtime/auth/DB cleanup with exit0 and no cleanup warnings. Test/example settlement acknowledgements remain trusted seam simulations, not real durable DB success. Worker first full-suite command used an insufficient120s timeout; only its completed600s retry and the parent's completed full run are counted as pass.

Actor settings alone feed admissions,turn deadlines and wire facts. Running settings publication is a derived clone under the existing owner mutex with seat/circulating facts. Lobby replies own settings/count/phase together; encode reads no later mutable publication. No new lock, DTO/schema change, factory/game-trait change, solver algorithm or settings mutation path. Source remains uncommitted at this gate. Actual prepared replacement is next Task20b2; parent20remainsincomplete.

Independent Oracle review: APPROVE, high confidence, no blockers (bg_f14704be / ses_e95568b05ffe2Bb31ffG8Ol8PE). Complete11path audit plus independently reproduced exact coherence case,49focused tests and real admin consumer. See task20b1-review.md. Only this prerequisite is approved; Task20 remains open.
