# Task20b2b Production Preparation: Recovered Implementation

Basefb9ce5511d606e11ed4fe640b8e9380d2cf40382,MAIN only. Producer bg_8333b4d9 / ses_e944fd2c8ffeLDMd4vWoK6AXy4 wrote a complete-looking10Rustpath draft before provider usage limits exhausted its fallbacks. Its completion/evidence note was unavailable; parent recovered and read every path and executed all results below independently. No unavailable worker output is counted as approval or initial RED evidence.

## Delivered Scope

- `runtime.rs` only registers settings and cfg-test modules; existing runtime lifecycle is unchanged.
- New `runtime/settings.rs` adds native `RoomService::update_settings(actor,member,checkedsettings)`. It checks live startup ownership, exact actor/member room identity and canonical registry Arc, takes the existing fail-fast jobs budget, awaits advisory actor eligibility, prepares custom lease using the SAME single-worker service for every custom configuration (including numeric), rechecks startup lifetime, and submits approved PreparedSettings/freshNlheGame factory. Automatic usesNone.
- Registry guard is released before any await. No new semaphore, cache, table copy, seat reservation, room-creation quota charge, stored registry lease, game/solver change, schema/DTO/wire acceptance or DB result acknowledgement.
- Existing generic actor rechecks mutable authority and first-hand/sole-seat restrictions at actual swap. Pre-enqueue cancellation releases provisional ownership; blocking worker retains its own permit; accepted enqueue remains effective after lost reply. Job permit is held through the live submission/reply future.
- The public method has a narrow documented `expect(too_many_arguments)` because its settled contract takes three independent capabilities/values plus receiver; no throwaway argument bundle or type/error suppression was introduced. Full strict Clippy passes.

## Exact10RustPaths

1. backend/src/ws/runtime.rs
2. backend/src/ws/runtime/settings.rs
3. backend/src/ws/runtime/settings_tests.rs
4. backend/tests/room_settings_service.rs
5. backend/tests/runtime/settings_authority.rs
6. backend/tests/runtime/settings_lease.rs
7. backend/tests/runtime/settings_modes.rs
8. backend/tests/runtime/settings_worker.rs
9. backend/examples/room_settings_service_consumer.rs
10. backend/examples/support/settings_service_scenario.rs

All are at most229physical lines, hence below250pureLOC. Existing assertions were not changed. Test-local custom serialization avoids contention on the one process-wide worker without adding production scheduling state.

## Scenario Proofs

- Five accepted automatic edits advance revisions without regrant/double circulation or charging creation quota; two later creations still fit the original principal quota.
- Custom4->custom6->numericcustom8->automatic preserves identity/code/admin/index, exact2400template counts and fixed custom bounds; later automatic admission uses4000default,3000minimum,5000maximum,2seatcapacity. Password remains necessary; repeat join grantsfalse.
- Foreign registry, mismatched actor/member, non-admin, another seat, live/pending hand and stopped runtime reject without mutation.
- Existing worker barrier proves custom Busy leaves old state readable, cancellation before submission changes nothing, automatic updates remain cheap while custom worker is held, and unauthorized/ineligible preflight precedes custom preparation.
- Unit job-budget/preflight cancellation/startup-drop case proves128jobbound, permit return, no startup-state pin and no mutation after owner drop. Generic accepted-cancelled-reply and worker-retained-permit proofs remain included from approved components.
- Updated custom actor survives cache churn and wrong-key/rejected candidates, reuses canonical backing and executes exact manual payment counts. Its unacknowledged outcome is returned on runtime shutdown, never claimed committed.

## Parent Actual Commands

| Command | Result |
| --- | --- |
| `rtk cargo test --locked --manifest-path backend/Cargo.toml --test room_settings_service --lib` | exit0,64passed/2suites/11.45s; unfiltered59library+5newintegration |
| `rtk cargo test --locked --manifest-path backend/Cargo.toml` | exit0,402passed/58suites/139.57s |
| `rtk cargo fmt --manifest-path backend/Cargo.toml --all -- --check` | exit0 |
| `rtk cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets -- -D warnings` | exit0,noissues |
| `rtk cargo build --locked --manifest-path backend/Cargo.toml` | exit0,1.40s |
| `rtk proxy npm.cmd --prefix frontend run test` | exit0,239tests/10files/13.64s,includingactualRustproducers |
| Frontend `run lint`, `run typecheck`, `run build` via rtk proxy npm.cmd | all exit0,42files/nochanges,110modules |
| Dynamic-executable prefixed diff whitespace check | exit0 |
| `lsp_diagnostics` on all10changedRustpaths | daemon/MCPtimeouts; UNVERIFIED,notclean |

## Real Production-Service Consumer

`rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_settings_service_consumer` exited0. Native RoomService mutation used actual startup-owned actors and matching custom/numeric leases; actual authenticated room WS and HTTP GET rooms agreed on settings, phase and occupancy. No fake fixture endpoint, wire mutation or outcome acknowledgement.

```text
cleanup: socket closed=true, server joined=true, room runtime joined=true, pending outcomes=Some(0), auth stopped/DB closed=true, auth rejects after shutdown=true; temporary fixture dropped
production RoomService: authenticated room WS and HTTP GET rooms agree; exact custom grant then numeric custom matching lease, fixed bounds/default admission/rejoin and denied edit verified; native mutation only, wire UpdateSettings disabled
```

No parent-owned QA process remains; no cleanup warnings on this consumer. Provider interruption/missing task metadata is recorded, not interpreted as no source work. Independent review is pending and no source commit or parentTask20completion is claimed. Transfer, terminal close, wire control acceptance, failed-persistence resume seam, Task21membership and Task22actualdurability remain open.
