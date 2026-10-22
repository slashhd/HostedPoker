# Task 44 Resumed

## Scope And Journal
- Read plan row44, single-checkout override, task44-learnings.md and surviving auth/store/supervisor/session/API/WS/test drafts. MAIN only; no Git/index/commit, worktree, global setting, solver, fixture, lobby or frontend edits.
- Existing completed-timeout draft ran green before edits: `rtk cargo test --test ws_idle storage_failure::actual_busy_timeout_preserves_known_leases_and_recovers -- --exact --nocapture` (1 passed,19 filtered); `rtk cargo test --test ws_idle -- --nocapture` (20 passed). These compressed outputs are preliminary, not the final raw evidence.
- Tighten timeout proof: read actual busy_timeout PRAGMA, measure from before activity submission, require the full5s completion, bound pending snapshot to1s as well as post-failure snapshot. Keep original and unrelated guest leases valid, hold BEGIN IMMEDIATE through owner completion and second failure, inspect raw metadata, then unlock and renew only through new valid socket activity.
- Planned mutation check: temporarily classify SQLITE_BUSY as fatal in store.rs, run the exact regression, restore that one-line mutation immediately. Existing deferred assertions run after socket/runtime/pool cleanup. No separate debug files or standalone processes.
- Owned runtime resources: dedicated Harness TCP listener/socket/actor/auth owner/SQLite temp fixture plus explicitly rolled-back BEGIN IMMEDIATE transaction. Existing fixtures remain read-only. No repeat historical cleanup.
- Shell discovery: `rg` is absent from PATH (`rtk rg` confirmed); specialized grep/glob used instead. Four initial discovery calls were rejected by PowerShell for an injected cmd-style environment prefix, before execution; subsequent commands use plain PowerShell-compatible invocations.

## Completed Mechanism
- Preserved surviving production drafts: `AuthError::MaintenanceUnavailable` is issued only by idempotent metadata touch for selected operational SQLite/IO/pool failures. Extended SQLite result codes are reduced to primary codes; unknown/integrity/schema errors remain fatal `Unavailable`. Credential rotation/mutation and durable identity reads retain fatal classification.
- `State::resolve` updates the original lease status only AFTER durable touch succeeds. Maintenance errors propagate to new authentication/session/admission, so no replacement authority or bootstrap fallback is granted. Existing supervisor already fail-closes `Unavailable` only; no supervisor edit needed.
- WS activity remains one bounded coalesced watch/future per registered connection, concurrently polled with read/write/revocation. Maintenance/capacity failure retains only independently valid existing authority. All other auth errors return and close. No policy lifetime, logout, rotation, principal, room or fixture change.
- This turn strengthened the timeout test and fixed narrow surviving test Clippy issues: release Harness promptly after close, share the actual proof by mutable borrow with explicit caller drop, retain boolean observations rather than non-Send boxed error results across awaits. No lint suppression.

## Red/Green Runtime Evidence
- Mutation command: `rtk proxy cargo test --test ws_idle storage_failure::actual_busy_timeout_preserves_known_leases_and_recovers -- --exact --nocapture` after temporarily removing primary code5 from the maintenance match. Actual1 executed/1 failed/19filtered, exit101; `busy_timeout_ms=5000 elapsed_ms=5620`, `fence_ok=false original_valid=false guest_valid=false`, metadata `(1000000,1043200,1604800)`. Failure: `maintenance failure must not stop the auth owner`. Socket, transaction, auth owner, actor/server and pool closed before assertion. Restored the exact one-line mutation immediately, leaving no production mutation.
- First raw full green after restoration:20 passed/0failed,21.60s. Both timeout drivers observed retained-lock completion5620/5624ms with original+guest valid and unchanged metadata.
- Final source full suite: `rtk proxy cargo test --test ws_idle -- --nocapture` TWICE after Clippy fixes,20/20 each,22.84s and20.59s. Latest retained-lock completions5610/5623ms, both `fence_ok=true original_valid=true guest_valid=true`, raw metadata unchanged `(1000000,1043200,1604800)`.
- In the completed timeout proof, actual registered snapshots complete under1s both before failure and AFTER owner fence completion while BEGIN IMMEDIATE is still held. A second completed failed UPDATE again leaves metadata unchanged. Only after rollback and NEW valid socket commands does raw metadata become `(1000100,1043300,1604800)`. No registered helper authentication/session call in this activity/failure/recovery window; unrelated bootstrap owner fence cannot renew the registered row.
- Expiry control: completed BUSY at trusted1043199 retains valid original lease, then trusted1043200 expires it; actual socket closes, token is rejected before AND after unlock, guest stays valid, durable tuple remains original. No resurrection.
- Fatal controls: real `SQLITE_CONSTRAINT_TRIGGER` metadata failure and real credential transaction BUSY both return fatal `Unavailable`, invalidate registered+guest leases and stop owner. Read-only metadata denies authentication/current-session and real HTTP/WS upgrade with503/no Set-Cookie, while known leases and durable tuple remain unchanged.
- Existing controls pass: active original lease beyond12h and same-file reopen; continuous activity capped at7d absolute; guest24h; inactivity; malformed input/wrong Pong; matching Pong; four logout/rotation orderings; cancellation/coalescing; capacity128; repeated closes.

## Actual Manual Socket/DB Driver
- `rtk proxy cargo test --test ws_idle blocked::main_43121_public_http_and_private_registered_socket_clock_proof -- --exact --nocapture`:1 passed/19filtered,12.94s, exit0. This is an actual TCP HTTP+WS+SQLite driver, not mocked HTTP or a source-only test.
- Observed `127.0.0.1:43121` GET `/api/v1/session` without cookie200; real `/ws`101 with exact Origin/subprotocol and redacted credentials; valid CSRF hello. Retained BEGIN IMMEDIATE completed BUSY after5609ms at configured5000ms; original+unrelated guest still valid, snapshots under1s, no durable extension, later valid activity after rollback renewed correctly.
- Driver drops socket, explicitly rolls back transaction, awaits auth shutdown/pool close and aborts+joins owned actor/server. Fixture Drop removes owned temp directory. Process/listener inspection after this isolated driver:0 `ws_idle*` processes and0 active43121 listeners. Final repeated suite also completed all explicit close paths. No standalone process/debug file created and no historical cleanup repeated.

## Scoped Gates
All commands below ran in MAIN/backend, normal inherited root `.cargo/config.toml`, shared `backend/target`, no overrides.
- `rtk proxy cargo test --test ws_security --test auth_policy --test auth_rotation --test auth_security --test auth_limits`:27 passed (12+2+1+7+5),0failed, exit0.
- `rtk proxy cargo test --lib auth::`:7 passed/38filtered,0failed, exit0, including store classification/reconciliation and owner cancellation/lifecycle.
- Final distinct targeted coverage:54 cases (20 idle+27 existing integration+7 auth unit); final idle suite repeated40 successful executions plus isolated manual1.
- `rtk proxy cargo clippy --lib --test ws_idle -- -D warnings`:exit0. Initial attempt found7 owned draft/test issues; corrected, then two clean runs. No unrelated solver edit.
- `rtk proxy cargo check --tests`:exit0. `rtk proxy cargo build`:exit0.
- `rtk proxy rustfmt --check --edition 2024 src/auth/error.rs src/auth/store.rs src/auth/store_tests.rs src/api/error.rs src/ws/connection.rs src/ws/handler.rs src/ws/connection/activity.rs tests/ws_idle.rs tests/ws_idle/probe.rs tests/ws_idle/blocked.rs tests/ws_idle/capacity.rs tests/ws_idle/expiry.rs tests/ws_idle/rotation.rs tests/ws_idle/storage_failure.rs tests/ws_idle/fatal_storage.rs`:exit0. One intermediate formatting check identified an assert layout; applied its exact formatting, final check clean.
- LSP diagnostics attempted on ALL15 owned Rust files, and repeated after edits on storage_failure/blocked/fatal_storage/store. Every request timed out (daemon30s or MCP request timeout). NO clean-LSP claim: actual compiler/check/build and warning-denied scoped Clippy are the honest fallback. No daemon/global settings changed.
- Broader all-targets/release/frontend gates remain parent-owned, not claimed here. Plan row44 left untouched for parent review/atomic commit.

## Exact Retained Files And Size Review
Full Task44 source handoff, including preserved drafts; counts exclude blank/comment lines but INCLUDE Rust attributes:
- `backend/src/auth/error.rs`:19 pure lines.
- `backend/src/auth/store.rs`:166; mutation check restored exactly.
- `backend/src/auth/store_tests.rs`:76.
- `backend/src/api/error.rs`:64; exhaustive503 mapping only.
- `backend/src/ws/connection.rs`:152.
- `backend/src/ws/handler.rs`:86.
- `backend/src/ws/connection/activity.rs`:35.
- `backend/tests/ws_idle.rs`:80.
- `backend/tests/ws_idle/probe.rs`:47.
- `backend/tests/ws_idle/blocked.rs`:149; modified this turn.
- `backend/tests/ws_idle/capacity.rs`:84.
- `backend/tests/ws_idle/expiry.rs`:163.
- `backend/tests/ws_idle/rotation.rs`:90.
- `backend/tests/ws_idle/storage_failure.rs`:242; modified this turn, warning band. Owns maintenance-failure behavior; split the read-only admission test into its own module before a future expansion, no expansion needed now.
- `backend/tests/ws_idle/fatal_storage.rs`:85; modified this turn.
- `.omo/notepads/openholdem-platform/task44-resumed.md`:new this turn. Existing task44-learnings/rawredgreen/manual/cleanup notes preserved, not rewritten.
- No auth supervisor edit, solver/chips/chip_service/nlhe edit, shared fixture edit, API rooms/lobby/frontend edit, manifest/config/global tooling edit, Git/index/commit operation or sibling/worktree access.
- Architectural self-review: each touched test module owns one failure/proof category; typed production boundaries unchanged; exhaustive auth classification retained; no new unsafe/casts/unwraps/production expects, defensive layer, parameter bundle, logging, negative names or speculative helpers. The shared socket proof has two real callers. Regression mutation genuinely fails; final tests exercise the live surface. No redundant production verification added; raw DB inspection is the independent test oracle required by the task.
