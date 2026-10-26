# Task20c2 Product Landing Receipt

MAIN only. Base: `6a7e3319aa624cc997752accbea8aae97ca30781`; branch: `master`.
Authority: exact authorized recommended R1/R2/R3 product groups only. Metadata/evidence landing is not authorized here.

## Preflight

- Read canonical task20c2-gate-final.md: FINAL APPROVE / HIGH confidence, no remaining findings.
- Read current task20c2-final-qa.md: post-correction COMPLETED PASS.
- Read recommended exact 27/4/1 plan; printed subjects, paths and coupling justifications before staging.
- Initial HEAD exactly matched base; index empty. Status, tracked diff, latest ten subjects and branch inspected.
- All 32 source SHA256 values matched the gate table. close_progress.rs: `2BD90C91264FD13E2F5A0100914C697F2F4D75D5EEB4AEA86BA65C1455BCB9A9`.
- .cargo/config.toml SHA256: `18CAA08F632696861C59E483FB4287A419FBB5169FDA12B9998B7D92DE1311CF`.
- Latest ten subjects are English semantic. No AGENTS.md found in workspace.
- All operations use the dynamic RTK wrapper. Identity is invocation-local Atlas <atlas@local.invalid>; no configuration writes.
- No source edits, QA commands, QA resources, or intermediate-commit build claims. Existing full gates apply to the same final source bytes, not independently executed intermediate boundaries.

## R1 Committed

Actual full hash: `6e577bf73d2ab1690221ea17d1813173d231b797`.
Subject: `feat(rooms): close rooms with ordered terminal delivery and safe rebinding`.

Exact 27 paths:

```text
backend/src/ws/actor.rs
backend/src/ws/actor_close.rs
backend/src/ws/actor_close_auth_tests.rs
backend/src/ws/actor_close_drain_tests.rs
backend/src/ws/actor_close_tests.rs
backend/src/ws/actor_departure.rs
backend/src/ws/actor_departure_tests.rs
backend/src/ws/actor_drain.rs
backend/src/ws/actor_members.rs
backend/src/ws/actor_settings.rs
backend/src/ws/actor_state.rs
backend/src/ws/actor_tests.rs
backend/src/ws/actor_transport.rs
backend/src/ws/admin.rs
backend/src/ws/codec.rs
backend/src/ws/commands.rs
backend/src/ws/delivery.rs
backend/src/ws/delivery_binding.rs
backend/src/ws/delivery_close_tests.rs
backend/src/ws/delivery_rebind_tests.rs
backend/src/ws/lobby.rs
backend/src/ws/mailbox.rs
backend/src/ws/mod.rs
backend/src/ws/ownership.rs
backend/src/ws/registry.rs
backend/src/ws/runtime/ownership.rs
backend/src/ws/transport.rs
```

Precommit: explicit filenames only; cached names exactly matched recommended R1; cached stat and full diff inspected for unintended paths/credentials; cached whitespace check passed. The typed OwnerState exhaustive consumers, Message/Operation routing, actor lifecycle/finalizer, production callers and direct tests are one authorized coherent strict-safe unit.
Postcommit: rev-parse HEAD and show --stat --format=fuller captured actual hash, Atlas identity, exactly one required coauthor trailer, 27 paths / 1201 insertions / 63 deletions. Index empty. Commit succeeded without hook rejection. This receipt was written before R2 staging.

## R2 Committed

Actual full hash: `59bc8fb6e1c5f07044bacbc0a6ae1dc816761ab4`.
Subject: `test(rooms): prove intentional close through authenticated sockets`.

Exact four paths:

```text
backend/tests/room_close.rs
backend/tests/support/close_wire.rs
backend/tests/support/close_deferred.rs
backend/tests/support/close_progress.rs
```

Precommit: explicit filenames only; cached names exactly matched R2; cached stat/full diff inspected, including all three helper imports and corrected terminal-first membership assertion; no embedded credentials or unintended paths found; cached whitespace check passed. The target and its three helper modules form one executable five-scenario integration proof.
Postcommit: rev-parse HEAD and show --stat --format=fuller captured actual hash, Atlas identity, exactly one required coauthor trailer, four paths / 738 insertions. Index empty. Commit succeeded without hook rejection. This receipt was updated before R3 staging.

## R3 Committed

Actual full hash: `bbc4342911775d2b4babf8054d1c3062e7e13f98`.
Subject: `test(rooms): add authenticated intentional close consumer`.

Exact path:

```text
backend/examples/room_close_consumer.rs
```

Precommit: explicit filename only; cached name/stat/full diff inspected; sole expected consumer path, helper imports already landed in R2, no credentials or unintended paths, cached whitespace check passed.
Postcommit: rev-parse HEAD and show --stat --format=fuller captured actual hash, Atlas identity, exactly one required coauthor trailer, one path / 25 insertions. Index empty. Commit succeeded without hook rejection. This receipt was updated immediately after R3 before final verification.

## Final Preservation: PASS

- rev-list --reverse from the exact base returned exactly R1, R2, R3, in that order, with the full hashes above.
- Each commit's diff-tree path set was compared against its recommended plan section: EXACT_PATHS=27 / 4 / 1. Each commit has exactly one required coauthor trailer. No metadata paths are in these commits.
- Final diff --cached --name-only returned no output: INDEX=EMPTY.
- Final status --short -- backend frontend e2e returned no output: product scope CLEAN.
- All 32 source SHA256 values were recomputed after R3 and matched every entry of the canonical gate table: FINAL_SOURCE_HASHES_MATCH=32/32. close_progress.rs retains `2BD90C91264FD13E2F5A0100914C697F2F4D75D5EEB4AEA86BA65C1455BCB9A9`.
- Final .cargo/config.toml SHA256 remains `18CAA08F632696861C59E483FB4287A419FBB5169FDA12B9998B7D92DE1311CF`.
- ls-files --error-unmatch with the explicit 13 canonical new Rust paths below succeeded with exit 0 and returned every path. All 13 are actually tracked.

```text
backend/examples/room_close_consumer.rs
backend/src/ws/actor_close.rs
backend/src/ws/actor_close_auth_tests.rs
backend/src/ws/actor_close_drain_tests.rs
backend/src/ws/actor_close_tests.rs
backend/src/ws/actor_drain.rs
backend/src/ws/delivery_binding.rs
backend/src/ws/delivery_close_tests.rs
backend/src/ws/delivery_rebind_tests.rs
backend/tests/room_close.rs
backend/tests/support/close_deferred.rs
backend/tests/support/close_progress.rs
backend/tests/support/close_wire.rs
```

The only remaining tracked worktree diff is the pre-existing `.omo/plans/openholdem-platform.md`. Unrelated untracked notes, boulder/drafts/run-continuation/ledger and browser artifacts remain untouched. This own landing receipt is intentionally unstaged/uncommitted; all C2 evidence remains for separately authorized metadata selection.

No product/source/test/config/schema/dependency edits, installs, configuration writes, history rewriting, push or PR. No new tests/build processes or QA resources were created. No intermediate commit was built or claimed independently green; existing canonical full QA and independent final approval apply to the preserved final bytes. No final Task20 completion or DB durability claim is made.
