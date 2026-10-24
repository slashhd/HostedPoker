# Task 20b2a Consumer Clippy Fix

## Scope

- Working directory: `C:\Users\leovo\Desktop\Programmieren\HostedPoker` (MAIN).
- Source write: `backend/examples/support/settings_scenario.rs` only.
- Evidence write: this note only. Caller, production code, tests, configuration, and other WIP were not edited. No staging or commits.
- Read the owned scenario and `backend/examples/room_settings_actor_consumer.rs` before editing.
- Baseline diagnostic evidence: `rtk recall a847531f9f90` reproduced the recorded two errors: `too_many_lines` (124/100) and `future_not_send` caused by `candidate()?` within an awaited argument.

## Change

- Extracted `Table::replace_and_observe` for replacement plus identity, grant, settings, role, and waiting-phase observations. `exercise` retains lobby, admission, denial, and play checks in their original order.
- Bound each checked `PreparedSettings` candidate in a separate statement before both `replace_settings(...).await` calls, ending the non-Send error temporary before suspension. Existing `Result` boundary unchanged.
- All original assertions and timing limits remain: exact WS settings, inventory/circulating grant, admin role, waiting/preflop phases, lobby coherence, invalid buy-in rejection, default new-member grant, forbidden non-admin mutation with unchanged state, authoritative 15s deadline, 25/50 blinds, stacks `[3950, 3975]`, and inclusive wire interval `14_900..=15_000`.
- Source size: 184 total lines, 180 nonblank/noncomment lines. `replace_and_observe` spans 43 lines including signature/braces; `exercise` spans 94 including multiline signature/braces. Every function is below 100 lines; file below 250 pure LOC.
- Architectural review: one responsibility (settings-replacement consumer scenario); existing typed boundaries preserved; no new variant discrimination, escape hatches, unsafe, lint suppression, defensive layer, parameter bundle, logging, or dependencies. The stage extraction is meaningful rather than an arbitrary wrapper. Existing consumer assertions are the behavioral proof; no new tests or production/API changes.

## Verification In This Turn

1. `rtk cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets -- -D warnings`: exit 0, `cargo clippy: No issues found`.
2. `rtk proxy rustfmt --check --edition 2024 backend/examples/support/settings_scenario.rs`: exit 0, no formatting diff; checked owned file only.
3. `lsp_diagnostics` for the changed Rust file: `MCP error -32001: Request timed out`. Not a clean diagnostics result. Compiler/Clippy gate above passed independently.
4. `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_settings_actor_consumer`: exit 0, dev compilation completed in 3.04s, actual consumer ran successfully through authenticated WS, actor, lobby, admission, denied edit, and hand-start checks.
5. LOC command `rtk proxy rg -c '^\s*\S' backend/examples/support/settings_scenario.rs` could not run because `rg` is absent from PATH. Dedicated grep count `^[ \t]*\S` on the owned file returned 180; the file contains no comments.

Cleanup receipt from the standalone run:

```text
cleanup: socket closed=true, server joined cancelled=true, actor joined cancelled=true, seat released=true, auth stopped and DB pool closed=true; temporary fixture dropped
public ActorHandle settings replacement: authenticated WS settings/grant/admin/phase and public lobby agree; denied edit unchanged; new admission, 15s deadline and 25/50 blind debits verified; wire UpdateSettings remains disabled
```

This is evidence for the bounded lint fix only, not approval or an entire Task 20 completion claim. The parent full-test results in the handoff were not rerun or claimed as this executor's results.
