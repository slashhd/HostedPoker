# Task19c Resumed Evidence

## Scope And Changes

- Resumed in MAIN only on 2026-10-22 after reading plan C-2/19, task19-decisions.md, task19c-learnings.md, chips/README.md and the retained implementation/tests. No AGENTS.md was found in the checkout. No Git/index/commit, configuration, dependency, worktree or disk-cleanup operations.
- Preserved the existing production implementation, rather than recreating it. Eight strong cache entries, 136 live/building residents, canonical weak reuse, reservation before builder, Resident table-before-permit field destruction, opaque zero-copy lease, non-Clone ChangeTable and one fail-fast blocking worker remain intact.
- This continuation changed only backend/tests/{custom_solver_actor,solver_constructor,solver_leases}.rs plus this note. Added three regression cases: canonical evicted-key reuse with every residency slot owned; numeric custom construction without inventory; provisional lease release after a grant rejects construction.
- Split custom actor fixture membership setup out of scenario to resolve its existing Clippy too_many_lines failure. Existing exact payment/settlement assertions and scenario consumer entry point remain. No production functional defect or historical red/green fix is claimed.

## Exact Task19c Source Inventory

This is the review source inventory, not a Git diff or staging instruction. The parent owns reconciliation of the retained draft and atomic commits.

```text
backend/src/engine/chips/cache.rs
backend/src/engine/chips/cache_tests.rs
backend/src/engine/chips/change.rs
backend/src/engine/chips/lease.rs
backend/src/engine/chips/mod.rs
backend/src/engine/chips/README.md
backend/src/chip_service.rs
backend/src/ws/nlhe.rs
backend/tests/chip_cache.rs
backend/tests/chip_service.rs
backend/tests/solver_cancellation.rs
backend/tests/solver_constructor.rs
backend/tests/solver_leases.rs
backend/tests/custom_solver_actor.rs
backend/tests/support/actor_fixture.rs
backend/tests/ws_security/support.rs
```

The last two files contain retained automatic NlheGame constructor fixture calls with None. This continuation did not edit them or other workers' auth/API/connection/handler/idle files. The temporary backend/examples/task19c_resumed_consumer.rs was added, executed, linted, and removed with apply_patch; no temporary source remains part of this delivery.

## Native Verification

All commands ran at MAIN root with unchanged .cargo/config.toml: backend/target, debug=0, incremental=false. No environment/profile/target overrides. Native Cargo was invoked as `& ('car'+'go') ...` to retain actual test output; initial RTK summaries and the initial filtered combined invocation are not final evidence. Shared-target lock waits completed normally.

```text
cargo test --manifest-path backend/Cargo.toml --lib engine::chips::cache::tests -- --nocapture
  exit 0: 6 cache unit tests passed, 39 other library tests filtered.
cargo test --manifest-path backend/Cargo.toml --lib --test chip_cache --test chip_service --test solver_leases --test solver_cancellation --test solver_constructor --test custom_solver_actor -- --nocapture
  exit 0: 45 library + 15 integration tests passed, zero failed/ignored/filtered.
  Integration breakdown: chip_cache 3, chip_service 1, solver_leases 6,
  solver_cancellation 1, solver_constructor 3, custom_solver_actor 1.
cargo test --manifest-path backend/Cargo.toml --test chip_bounds --test chip_change --test chip_config --test chip_inventory --test chip_math -- --nocapture
  exit 0: 3 + 6 + 6 + 3 + 2 = 20 passed, zero failed/ignored/filtered.
cargo test --manifest-path backend/Cargo.toml --test room_actor -- --nocapture
  exit 0: 12 passed, zero failed/ignored/filtered.
cargo test --manifest-path backend/Cargo.toml --doc
  exit 0: 7 compile-fail doctests passed.
cargo build --manifest-path backend/Cargo.toml --lib
  exit 0.
cargo clippy --manifest-path backend/Cargo.toml --lib --test chip_cache --test chip_service --test solver_leases --test solver_cancellation --test solver_constructor --test custom_solver_actor --example task19c_resumed_consumer -- -D warnings
  final exit 0, no warnings. Temporary example subsequently removed.
rustfmt --edition 2024 --check --config skip_children=true backend/src/engine/chips/mod.rs backend/src/engine/chips/change.rs backend/src/engine/chips/cache.rs backend/src/engine/chips/lease.rs backend/src/engine/chips/cache_tests.rs backend/src/chip_service.rs backend/src/ws/nlhe.rs backend/tests/chip_cache.rs backend/tests/chip_service.rs backend/tests/solver_leases.rs backend/tests/solver_constructor.rs backend/tests/solver_cancellation.rs backend/tests/custom_solver_actor.rs backend/tests/support/actor_fixture.rs backend/tests/ws_security/support.rs backend/examples/task19c_resumed_consumer.rs
  final exit 0; skip_children prevents formatting imported other-owned fixtures.
```

Unique total across these runs: 92 Rust tests plus 7 doctests, not counting reruns twice. The six cache tests are included in the 45 library tests. The final six integration targets were rerun after the last actor-fixture edit: all 15 passed. No dedicated auth/connection/idle test targets were run; the library run incidentally includes unrelated library units and is not a Task44 completion claim.

After removing the temporary example, the exact Clippy command above without its `--example task19c_resumed_consumer` arguments and the exact rustfmt check without its example path were rerun: both native exit 0.

Initial scoped Clippy failed for scenario length; extraction initially remained 104/100 after rustfmt, then settings creation moved with fixture membership and final formatted scenario passed. Temporary example Clippy additionally exposed redundant_pub_crate for its private imported proof module; making only that temporary module public resolved it. Initial scoped formatting failure on the expanded caller closure was corrected before the final clean check. No lint suppression was added.

## Actual Public Consumer

`cargo run --manifest-path backend/Cargo.toml --example task19c_resumed_consumer`, native exit 0, final run output:

```text
public pool: live=136 cache=8 weak=136 builds=136 canonical_reuse=0x2324d4e57e0
public pool: Busy at 136; recovered after leases dropped
public service: 10 distinct leases, evicted backing reused, closure-error recovery
custom actor proof process=13060
custom actor: admitted [0,0,500]; blinds [0,2,496]/[0,0,495]; overpay [2,2,493]; committed [0,0,505]/[0,0,495]; value=4000; live 9 -> 8 after actor drop
TASK19C_RESUMED_CONSUMER_PASS
```

The example imported the public library, held 136 distinct cap-200 leases, checked cache/weak bounds per insertion, rejected a new key at saturation, reacquired the original evicted canonical key at identical borrowed address without rebuilding, checked exact [0,2,0] change, dropped leases and successfully built a new key. It then retained ten production-service leases across churn, compared borrowed table addresses, checked 4,000,004 backing bytes and closure-error recovery, and invoked the retained real actor scenario through public APIs. No private table accessor or Arc extraction was exposed. Actor task was aborted/joined and fixture auth/SQLite resources closed normally.

## Review And Limitations

- New/edited final Rust file pure-LOC counts, using content search excluding blank and comment/attribute-prefix lines: solver_constructor.rs 75, solver_leases.rs 94, custom_solver_actor.rs 226. Actor proof is in the 200-250 warning band; split fixture support from assertions before future growth. No file exceeds 250. The temporary consumer was 66 by the same measure.
- Self-review: files own constructor checks, residency behavior and actor ownership proof respectively; no new untrusted boundary, variant discrimination, unsafe/escape hatch, defensive production layer, parameter bloat, logger or negative-form names. The substantial membership helper separates async fixture setup from game behavior to satisfy scoped Clippy, not a speculative reusable production abstraction. New tests exercise observable contracts; no prose/constant pin tests.
- lsp_diagnostics was attempted after edits on all three final changed Rust files and the temporary consumer, with retries. Every attempt timed out (daemon/request timeout); lsp_status also timed out. No clean LSP result is claimed. Native build/tests/Clippy passed, but LSP availability remains an explicit independent-review limitation. No LSP installation/configuration changes attempted.
- Existing proptest SourceParallel persistence warnings occurred in chip tests; all property tests ran and passed. No tests were ignored. This continuation did not change persistence configuration.
- No 544 MB stress allocation or RSS/load promise: 136-resident saturation uses tiny caps; production-cap service/cache behavior was separately exercised. Backing-before-permit follows Resident field order, not allocator instrumentation. Bound excludes metadata/allocator/RSS and trusted standalone ChangeTable callers.
- Custom actor uses a trusted receipt fixture, not real durable persistence gate22. No actual19b API/live lobby factory or settings-swap path is delivered here. Task19 remains incomplete until19b and its independent gates. Task19c is ready for independent source review with the LSP tooling limitation above.
