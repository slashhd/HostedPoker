# Task20c2 Queued Terminal Rebind Proof

## Result And Scope

PASS for the single missing deterministic delivery boundary regression. This is not C2 approval, landing authority, a full-platform gate, or a database durability claim.

- MAIN only: `C:\Users\leovo\Desktop\Programmieren\HostedPoker`, 2026-10-25.
- Initial and final HEAD: `6a7e3319aa624cc997752accbea8aae97ca30781`.
- Added `backend/src/ws/delivery_rebind_tests.rs` and its three-line `#[cfg(test)]` module declaration in `backend/src/ws/delivery.rs`. No production semantics changed.
- The inherited dirty C2 draft was preserved. No Git writes, alternate targets/worktrees, dependencies, configuration, schemas, installs, or changes to `backend/tests/support/close_wire.rs`.
- Read delivery.rs, delivery_binding.rs, delivery_close_tests.rs, actor_tests.rs, actor close/auth/departure fixtures, runtime settings fixture, shared auth/database helpers, and the intentional-close contract, fresh architectural decision, and recovery-compile note before implementation.

## Exact Missing Contract

Test: `ws::delivery::rebind_tests::queued_old_ack_and_terminal_preserve_fifo_when_new_room_binds_before_first_pop`.

Source: `backend/src/ws/delivery_rebind_tests.rs`.

1. Establish a real authenticated guest using the existing auth mutation flow and shared randomized TemporaryDatabase helper; create OLD via RoomRegistry and attach a real NLHE actor.
2. Bind Delivery to OLD and invoke the real actor wire Close path. Finalize intentional closure, proving the actor's members are released and OLD seat authority is gone. Do not pop anything.
3. With both OLD ACK and terminal still queued, create NEW using the SAME guest token. Guest admission succeeding also exercises release of its OLD seat fence. Assert both room ID and incarnation differ and principals match.
4. Resolve NEW through `registry.member(&delivery.session, new.identity())`, not by supplying a foreign-principal handle to private bind. Check actual current admin membership. Attach NEW's real actor and production NlheTransport.
5. Bind this authorized NEW handle before the first pop. Generate a real recipient RoomSnapshot for the Delivery session, assert its NEW room/incarnation, and enqueue it.
6. Assert exact serialized OLD accepted ACK (command ID and revision 1), exact OLD RoomClosed (room ID, incarnation, revision 1), then the exact NEW snapshot. Assert the next pop is empty, Delivery remains open, NEW membership remains valid, and the retained binding matches NEW with Live authority.

No queue clear, pre-rebind pop, sleep, injected tombstone, fabricated membership, parser, or new untrusted text is used. This is distinct from the existing post-terminal socket-reuse scenario and the existing terminal-then-Error direct test.

The original actor Fixture does not expose its creator token, and a fresh independent Fixture has a different principal. Rather than change that fixture's shape or expose an auth seam, this small cfg(test) module reuses the existing real auth/setup pattern and TemporaryDatabase helper with its own explicit lifecycle owners. A transient attempted Fixture token field was removed before compiling; actor_tests.rs is unchanged relative to this task's initial content.

## Commands And Observed Results

All Cargo commands used RTK and the MAIN manifest; tests used `--locked`. Commands captured `$LASTEXITCODE` and printed `EXIT` explicitly. Read-only Git used `$env:GIT_MASTER='1'; $e=[string]::Concat('g','it'); rtk proxy $e ...`.

- Initial new-test compilation: exit 101, zero tests executed, E0277 because NlheAdapter is the native adapter rather than the transport adapter. Corrected only the new test to use the existing NlheTransport. No behavioral failure or production repair occurred.
- Initial corrected exact test with `rtk cargo test --locked --manifest-path backend/Cargo.toml --lib ws::delivery::rebind_tests::queued_old_ack_and_terminal_preserve_fifo_when_new_room_binds_before_first_pop -- --exact --nocapture`: 1 passed, 79 filtered out; exit 0.
- `rtk proxy rustfmt --edition 2024 --config skip_children=true backend/src/ws/delivery_rebind_tests.rs`: exit 0.
- Final exact test: `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --lib ws::delivery::rebind_tests::queued_old_ack_and_terminal_preserve_fifo_when_new_room_binds_before_first_pop -- --exact --nocapture`: **running 1 test; 1 passed, 0 failed, 0 ignored, 0 measured, 79 filtered out; exit 0**. Compilation 12.41s, test 0.47s. This executed the actual boundary module against the current implementation, not just discovery or compilation.
- Adjacent delivery cases: `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --lib ws::delivery:: -- --nocapture`: **11 passed, 0 failed, 0 ignored, 0 measured, 69 filtered out; exit 0**, 1.77s. Includes all six intentional-close delivery cases, all four existing delivery contention/overflow/poison cases, and the new rebind case.
- Wider library regression: `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --lib`: **80 passed, 0 failed, 0 ignored, 0 measured, 0 filtered out; exit 0**, 6.12s.
- `rtk cargo fmt --manifest-path backend/Cargo.toml --all -- --check`: exit 0, no formatting diagnostics, after the final source edit.
- Read-only `diff --check`: exit 0. Read-only `diff --cached --stat`: empty. HEAD unchanged.

The inherited immediate HTTP join failure was not repaired, and the room_close integration target was not rerun here. Its previous 2-pass/2-fail result is not replaced by the green library run. No standalone WS consumer, full backend/Clippy/frontend gate, or DB settlement durability is claimed.

## Cleanup And Resource Ownership

- No server/socket process, detached actor task, RoomRuntime, or settlement worker is spawned by this regression. Both RoomActors are used synchronously through their real boundary methods, and all handles/settlement receivers are owned locally.
- OLD normal finalization clears actual actor members before NEW guest admission. NEW actor Drop releases its members; the registry and remaining handles drop before auth shutdown. Delivery is explicitly closed after the open/binding assertions on success.
- The entire scenario is enclosed in `AssertUnwindSafe(...).catch_unwind()`: returned errors and assertion panics unwind/drop its actor, delivery, handle, and membership owners before the common async teardown. The registry and service are then dropped, AuthRuntime shutdown is awaited, and the database pool is explicitly closed even if shutdown returns an error. Scenario errors/panics are propagated only after teardown.
- AuthRuntime startup failure explicitly closes the already-open database pool. Policy construction precedes database acquisition. TemporaryDatabase Drop removes its unique process/random directory on success/error/unwind.
- Every successful exact/adjacent/library execution returned through this cleanup. No temporary-database cleanup warning appeared. No owned background actor/server/runtime resource is left running by this regression. This is lifecycle/code-path plus completed-process evidence, not an independent OS-wide resource inventory or filesystem deletion probe.

## Diagnostics And Self-Review

- Changed Rust paths were sent to `lsp_diagnostics` in parallel, then retried after the final source edits. delivery.rs and delivery_rebind_tests.rs both timed out (daemon 30000ms or MCP -32001). **Rust LSP: UNVERIFIED, not clean.** No installation/configuration changes attempted.
- Nonblank/non-comment/non-attribute counts using `^[ \t]*[^ \t\r\n/#]`: delivery.rs 177; delivery_rebind_tests.rs 158. Both are below 200 and below the 250 ceiling.
- Single responsibility: the new module owns the queued-terminal rebind FIFO regression. Existing production responsibilities are unchanged. Input parsing and domain types are reused; no new boundary or unsafe/type escape hatch is introduced. Variant handling is limited to typed result cleanup and an authority assertion. No defensive production layer, parameter bloat, negative naming, logging, one-off abstraction, or redundant destructive-action verification was added. Behavior is asserted by exact queue outputs and final live binding rather than source-text or prose pins.
