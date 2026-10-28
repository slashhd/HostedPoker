# C3 Run 3 Commit Preparation

Status: COMPLETE - read-only commit preparation. Opened INPROGRESS before investigation. Not independent approval or landing authorization.

Actual start UTC: 2026-10-28T00:13:54.7677969Z.
Timebox: 20 minutes, local deadline 2026-10-28T00:33:54.7677969Z, before requested outer bound 2026-10-28T02:08:52Z.
All timestamps report the actual tool UTC clock.

Scope: frozen C3 product delta on MAIN workspace only, expected master HEAD 4aa714742df8714cc7a12d1e63cb24d79a434543. No staging, commits, product changes, QA commands, or plan checkbox edits.

Initial index SHA256: 41F0C1187F9D218082954CC6FA7AE8BA2AD7BB8D75A52CCFD7CE50B55E6EAE52.
Initial HEAD/staged names and final invariant observations are recorded below.

## Read-Only Baseline And Scope

Initial observed HEAD: `4aa714742df8714cc7a12d1e63cb24d79a434543`; branch: `master`.
Initial `diff --cached --name-only`: empty. No candidate path is staged.
Workspace: `C:/Users/leovo/Desktop/Programmieren/HostedPoker`; no other worktree consulted or switched.

Discovery: 19 tracked modified product paths plus 23 untracked Rust paths = **42 product paths**, all backend Rust. No frontend/e2e/manifests/locks/config product delta. Full status also includes the tracked platform plan and historical untracked `.omo` and `.playwright-mcp` records; they are not product ownership. Diffstat alone omits all 23 new sources and is not the staging inventory.

Read Task20 and its current C3 subitems, complete C3 architecture/contract, C2 commit plan, shared learnings/issues, core behavioral-RED history, final private-proof receipt, native/wire execution receipts, fixture composition/recovery and final private strict receipt. Read actual new module roots, consumers, extracted fixtures, tracker and private proofs, tracked source patches and importer references. No repository AGENTS.md found; the checked Desktop and Programmieren ancestor paths were also absent. Known absent rg was not retried; dedicated content search used.

Latest private retry proof identity read from the final strict receipt: `77789B9F5B9FB7EF2CB01430B19A00B07353E6D1DB7EBCC09DBA1FB21B140938`. The earlier shared-fixture receipt's whole-backend strict blocker is historical: the subsequent private-strict receipt records 93 library tests, whole-backend strict Clippy and format PASS after exactly two named-local fixes. This planner neither ran those commands nor promotes their result to full QA/approval. Concurrent whole-candidate QA belongs to its assigned worker; its evolving artifact is not used to infer a final result here.

## Style Detection Result

Analyzed actual `log --oneline -10`, not a presumed repository convention.
Language: English 10/10 (100%); secondary 0. Style: SEMANTIC 10/10 (100%); plain 0; short 0.
Prefixes: four docs, three feat(rooms), three test(rooms).
Actual examples:

- `docs: record reviewed intentional room closure`
- `feat(rooms): close rooms with ordered terminal delivery and safe rebinding`
- `test(rooms): prove intentional close through authenticated sockets`

All subjects below follow English conventional style. NEW_ONLY is the eventual strategy on master; this is not permission to execute it.

## Dependency-Ordered Exact Product Ownership

The following nine groups are disjoint whole-file assignments. Each product path occurs exactly once in this ownership inventory. `M` means tracked modified; `NEW [ ]` is the exact new-path tracking checklist for a future authorized worker, not an assertion that tracking happened. Do not mark those boxes until actual exact-path `ls-files --error-unmatch` verification succeeds after authorized landing.

### G1: Extract Shared Room Fixture

Subject: `test(rooms): extract shared guest room fixture`
Depends on: baseline only. Count: 2 (1 M + 1 NEW).

| State | Exact Path |
| --- | --- |
| M | backend/tests/support/rooms.rs |
| NEW [ ] | backend/tests/support/room_fixture.rs |

Atomicity: the existing rooms facade declares the extracted module and reexports its Fixture/helpers while retaining register/logout; moving either file alone leaves missing definitions or duplicates instead of the one resource owner. The extracted identity method is visible to its immediate parent facade; existing account-capable users remain intact. The new module uses the already tracked crate-root database owner. Neither file calls C3 fail/retry, so this pair can precede C3 core without an unused production primitive.

### G2: Extract Shared HTTP Server Owner

Subject: `test(rooms): compose lobby fixtures over shared HTTP transport`
Depends on: G1 in this chosen ordering. Count: 2 (1 M + 1 NEW).

| State | Exact Path |
| --- | --- |
| M | backend/tests/support/lobby_http.rs |
| NEW [ ] | backend/tests/support/http_server.rs |

Atomicity: lobby_http declares the new server child, delegates typed Reply parsing/status checks and GET/request operations, and preserves the RoomService/POST facade through Deref; both files are required to retain the existing server/runtime/auth cleanup owner and old call sites. The server imports crate::rooms::Fixture and existing runtime APIs, not C3. G1 and G2 need no edits to their unchanged integration/consumer roots.

### G3: Extract Authenticated Socket Transport

Subject: `test(rooms): extract reusable authenticated socket transport`
Depends on: baseline only; ordered after G2 for a simple serial sequence. Count: 2 (1 M + 1 NEW).

| State | Exact Path |
| --- | --- |
| M | backend/examples/support/admin_socket.rs |
| NEW [ ] | backend/examples/support/socket_transport.rs |

Atomicity: admin_socket now declares and reexports transport while retaining phase decoding; the child owns its own Result alias and authenticated connect/receive implementation, so the pair keeps all existing nested and root-level import contexts valid without any C3 reference.

### G4: Separate Immediate Close Narrative From Wire Commands

Subject: `test(rooms): compose close proofs from focused socket helpers`
Depends on: G1-G3. Count: 6 (5 M + 1 NEW).

| State | Exact Path |
| --- | --- |
| M | backend/tests/support/close_wire.rs |
| NEW [ ] | backend/tests/support/close_immediate.rs |
| M | backend/tests/support/close_deferred.rs |
| M | backend/tests/support/close_progress.rs |
| M | backend/tests/room_close.rs |
| M | backend/examples/room_close_consumer.rs |

Precise six-path reason: close_wire removes its nested socket owner and immediate scenario, the moved scenario calls its retained wire helpers, deferred/progress switch to the root socket, and BOTH executable roots must declare socket/immediate and redirect immediate calls in the same commit or their module paths/calls fail to resolve.

This is inseparable importer wiring for the existing C2 five-case proof and consumer, not a new C3 scenario. It needs no C3 API and can land before G5 once the whole candidate is approved. The tracked C2 consumer cannot be deferred like the NEW C3 consumers: its current source already needs this same extraction to compile. No hunk splitting is proposed.

G1-G4 together account for the separable portion of the 20-path fixture recovery: 12 paths (8 tracked + 4 new). Its other eight paths are already NEW C3 wire proof/root/consumer files and belong wholly to G8/G9, not an extra fixture commit or a second ownership entry. Do not copy the recovery worker's 20-path edit scope directly into a landing stage set.

### G5: Activate Owned Failure/Retry And Migrate Private Tests

Subject: `feat(rooms): retry explicit settlement failures with owned receipts`
Depends on: baseline runtime; G1-G4 precede it by chosen ordering, not a production dependency. Count: 15 (11 M + 4 NEW).

| State | Exact Path |
| --- | --- |
| M | backend/src/ws/settlement_port.rs |
| NEW [ ] | backend/src/ws/actor_settlement.rs |
| M | backend/src/ws/actor.rs |
| M | backend/src/ws/actor_state.rs |
| M | backend/src/ws/admin.rs |
| M | backend/src/ws/actor_transport.rs |
| M | backend/src/ws/commands.rs |
| M | backend/src/ws/mailbox.rs |
| M | backend/src/ws/mod.rs |
| M | backend/src/ws/actor_tests.rs |
| M | backend/src/ws/actor_close_tests.rs |
| M | backend/src/ws/actor_departure_tests.rs |
| NEW [ ] | backend/src/ws/actor_settlement_tests.rs |
| NEW [ ] | backend/src/ws/actor_settlement_retry_tests.rs |
| NEW [ ] | backend/src/ws/actor_settlement_edges_tests.rs |

Precise 15-path reason: the private receipt payload change, actor tracker/initialization/select loop, moved submission/completion methods, paired native/wire failed overlays, authorized retry dispatch, removal of the Storage enum ingress, public Resume documentation, module registrations, retained fixture receiver/destructure changes and real-capability regression helpers/tests must migrate together because current producers, consumers and test constructors directly reference the new types/methods and the removed ingress has no valid compatibility implementation.

Compilation constraints: changing only the port breaks the old receiver type; adding only actor_settlement lacks actor.settlement and visible transition helpers; deleting Storage without test migration leaves invalid constructors; actor_tests explicitly declares all three new test modules, edges imports retry helpers, and migrated close/base tests call finish/drive_settlement implemented in the new settlement tests. Pair every direct private proof with activation. The tiny departure destructure adjustment is required by the newly retained Fixture receiver, not a departure feature.

Semantic constraints: failure must expose BOTH PersistenceFailed phase and Failed settlement status; accepting retry without the auth/close ordering and try_send-before-mutation guarantees would expose an incomplete operation. Keep pause independence, cancellation-safe live receiver ownership, exact success and terminal ordering together. The private strict two-local fix is part of the final NEW retry-test file, not a standalone follow-up commit. The ownership compile_fail example travels with its API. No dead-code suppression, stubs, extra attempt token, temporary Storage compatibility or product source rewriting is permitted to manufacture smaller groups.

### G6: Add Complete Native Integration Proof

Subject: `test(rooms): prove identical native settlement failure retries`
Depends on: G1 and G5. Count: 6 NEW.

| State | Exact Path |
| --- | --- |
| NEW [ ] | backend/tests/room_settlement_failure_native.rs |
| NEW [ ] | backend/tests/settlement_failure_native/mod.rs |
| NEW [ ] | backend/tests/settlement_failure_native/controls.rs |
| NEW [ ] | backend/tests/settlement_failure_native/flow.rs |
| NEW [ ] | backend/tests/settlement_failure_native/outcome.rs |
| NEW [ ] | backend/tests/settlement_failure_native/scenarios.rs |

Precise six-path reason: the integration root invokes run/Case from mod, which declares all four helper children; scenarios calls controls/flow/outcome and flow itself calls outcome, so root plus complete helper tree is the smallest existing-file boundary that executes all five registered cases without missing modules or orphan code.

The existing tracked Poker/database/account fixtures are dependencies, not changed paths or staging additions. This proof uses the actual public fail/Resume capability, saved full outcome, pause and prior-result checks. It supplements G5's direct tests, so no sole implementation test is deferred.

### G7: Add Native Executable Consumer

Subject: `test(rooms): add native settlement failure retry consumer`
Depends on: G6 (therefore G1/G5). Count: 1 NEW.

| State | Exact Path |
| --- | --- |
| NEW [ ] | backend/examples/room_settlement_failure_native_consumer.rs |

Atomicity: standalone additional public-library consumer imports the already complete G6 module tree and runs its five cases; it contributes no symbol needed by G6. Receipts remain fixture-only/no DB durability and cleanup-gated.

### G8: Add Complete Authenticated Wire/Lobby Proof

Subject: `test(rooms): prove failed settlement retry through authenticated sockets`
Depends on: G1-G5; does NOT depend on G6/G7. Count: 7 NEW.

| State | Exact Path |
| --- | --- |
| NEW [ ] | backend/tests/room_settlement_failure.rs |
| NEW [ ] | backend/tests/settlement_failure_wire/mod.rs |
| NEW [ ] | backend/tests/settlement_failure_wire/checks.rs |
| NEW [ ] | backend/tests/settlement_failure_wire/observations.rs |
| NEW [ ] | backend/tests/settlement_failure_wire/opening.rs |
| NEW [ ] | backend/tests/settlement_failure_wire/scenario.rs |
| NEW [ ] | backend/tests/settlement_failure_wire/transitions.rs |

Precise seven-path reason: the integration root selects minimal HTTP/guest/socket/wire fixtures and invokes exercise, mod declares all five helper children and owns cleanup, and their scenario/transition/observation/check calls resolve across that tree, so no root or helper subset is a complete executable three-timing proof.

These final sources select the extracted HTTP/room/socket owners instead of the rich C2 facades, while retaining raw-GET typed decoding/status checks. Existing tracked Table/database helpers need no new stage entry. Proof covers paired failed visibility, prior result/privacy, native retry, close before/after failure and HandCompleted-before-RoomClosed; it does not activate wire Resume or establish SQLite durability.

### G9: Add Authenticated Socket Consumer

Subject: `test(rooms): add authenticated settlement failure retry consumer`
Depends on: G8. Count: 1 NEW.

| State | Exact Path |
| --- | --- |
| NEW [ ] | backend/examples/room_settlement_failure_consumer.rs |

Atomicity: this additional executable imports the already complete G8 helpers plus G1-G4 minimal fixture/transport composition and runs three timings; the integration proof has no dependency on this entry point. Keep trusted-fixture/no-durability labels.

## Accounting And Later Exact Tracking Checklist

Product ownership totals: G1 2 + G2 2 + G3 2 + G4 6 + G5 15 + G6 6 + G7 1 + G8 7 + G9 1 = **42**. Tracked: 1+1+1+5+11=19. New: 1+1+1+1+4+6+1+7+1=23. No repeated ownership path, directory globs, unlisted helper, partial-file or hunk-staging boundary.

Every `NEW [ ]` row above is the exact-path later tracking checklist: G1/G2/G3/G4 each one, G5 four, G6 six, G7 one, G8 seven, G9 one. Before execution, compare those 23 rows to a fresh repository-wide untracked `.rs` query; after each authorized commit verify the corresponding exact paths with `ls-files --error-unmatch`, then verify all 23 are tracked. A root is not complete merely because its file is tracked: every declared child in G5/G6/G8 must be present too. Staging and this later verification have NOT happened here.

Chosen total: nine product commits plus separate conditional evidence. A mechanical ceil(42/3)=14 quota is deliberately not followed: it would split the documented 15-path core migration and six/seven-path module trees or force hunk tricks. User-specified buildable semantic boundaries take precedence. Four small independent fixture extractions prevent bundling the unrelated fixture work into the core. Recommended linear order: G1 -> G2 -> G3 -> G4 -> G5 -> G6 -> G7 -> G8 -> G9 -> E1. Dependencies above permit other topological orders, but not consumers before their helpers.

Boundary status: source/dependency-reasoned ONLY, not independently compiled/linted as intermediate commits. Complete-candidate QA is not proof of every prefix. A future authorized worker must reconcile prefix checks with the sole QA owner's handoff; this planner ran no Cargo/npm/build/LSP. If a prefix fails strict validation, stop and report the exact compilation coupling to the parent rather than adding suppressions, changing frozen code or silently repartitioning.

## E1: Separate Conditional Evidence Commit

Provisional subject: `docs: record reviewed settlement failure retry proofs`.
Depends on: actual successful current whole-candidate QA, ONE independent APPROVE for the same frozen bytes, parent authorization of exact stage paths, and completed product landing. This note is none of those gates.

Relevant existing C3 receipt candidates, not automatic inclusion:

```text
.omo/notepads/openholdem-platform/task20c3-architecture.md
.omo/notepads/openholdem-platform/task20c3-contract.md
.omo/notepads/openholdem-platform/task20c3-core.md
.omo/notepads/openholdem-platform/task20c3-resume2-private-proof.md
.omo/notepads/openholdem-platform/task20c3-resume3-native-execution.md
.omo/notepads/openholdem-platform/task20c3-run3-expiry-fixture.md
.omo/notepads/openholdem-platform/task20c3-run3-wire-execution.md
.omo/notepads/openholdem-platform/task20c3-run3-fixture-recovery.md
.omo/notepads/openholdem-platform/task20c3-run3-private-strict.md
.omo/notepads/openholdem-platform/task20c3-run3-frontend-static.md
.omo/notepads/openholdem-platform/task20c3-run3-final-qa.md
```

These preserve normative decisions, actual RED/history, private/public proof execution, repaired fixture/strict results and current full QA provenance. Earlier interrupted headings must retain their chronology and limits; a filename or existence is not PASS. The evolving final-QA receipt requires actual completion and source-identity reconciliation before selection. The future independent gate and landing receipts are not yet established by this planning task; parent must identify their actual exact paths/content before extending this evidence allowlist, not invent a receipt or treat session metadata as a verdict. No session lookup success is claimed; the plan stands on actual files and Git observations.

Evidence atomicity: these records describe the same C3 freeze and its distinct design/RED/proof/repair/gate provenance without supplying Rust symbols, so they can be reviewed and committed separately after the final disposition; they must never be used to imply approval before a completed independent verdict.

Conditional plan path: `.omo/plans/openholdem-platform.md` ONLY after parent isolates/reconciles a C3-only plan delta. The actual current whole-file diff also changes Task21-24 and Task27-42 blocked statuses, so **DO NOT stage its current whole-file diff as C3 evidence**. This task performs no plan edit or hunk staging. If the parent cannot supply a clean C3-only whole-file candidate under its own authority, exclude the path from E1.

Exclude from E1: this preparation artifact, previous C2 commit plan, broad learnings/issues/decisions/problems, abandoned composition baseline dump, recovery/handoff drafts unless separately justified, boulder/run-continuation/ledger state, unrelated task notes, `.omo/drafts`, `.playwright-mcp` logs/snapshots, generated output, DB/token/password/session/secret material. Do not broadly stage `.omo` or use historical status as a product allowlist.

## Verification And Authority Boundary

All Git reads used `$env:GIT_MASTER='1'; $exe=[string]::Concat('g','it'); rtk proxy $exe --no-optional-locks ...` from MAIN. Successful queries: full short status with all untracked paths, diffstat, cached names, ten-message log, HEAD/branch rev-parse, untracked Rust inventory, tracked product name list, ws diff, examples/tests diff and platform-plan diff. RTK's no-hook warning is informational; no hook installation attempted.

Manual planning QA: traced module declarations through roots/helpers and old importers; reconciled all 19 tracked and 23 new product paths against disjoint groups; separated the 20-path fixture edit receipt into its 12 separable fixture paths plus eight already-new C3 wire paths; checked removal of synthetic Storage references and complete private proof registrations. No test/build/LSP/runtime command was run, as required. No new source, script, service or QA resource created.

Only this artifact is planner-owned and written. No index tricks, staging, commit, reset, stash, revert, amend, rebase, checkout, push, fetch, configuration change, worktree action or source/lock/cache operation. Final invariants will be appended after readback.

### Final Readback And Preservation

Final verification UTC: **2026-10-28T00:17:04.1443344Z**, within the 20-minute timebox and outer deadline.
Full artifact readback completed; dedicated ownership-row count returned **42**. Manually reconciled each exact path against initial/final Git product inventory: **19 M / 23 NEW**, no missing/duplicate ownership entry. Every new declared helper is included with its owning group.

| Invariant | Initial | Final |
| --- | --- | --- |
| Branch | master | master |
| HEAD | 4aa714742df8714cc7a12d1e63cb24d79a434543 | 4aa714742df8714cc7a12d1e63cb24d79a434543 |
| Index SHA256 | 41F0C1187F9D218082954CC6FA7AE8BA2AD7BB8D75A52CCFD7CE50B55E6EAE52 | 41F0C1187F9D218082954CC6FA7AE8BA2AD7BB8D75A52CCFD7CE50B55E6EAE52 |
| Cached/staged names | empty | empty |
| Product status set | 19 modified + 23 untracked | same 19 modified + 23 untracked |

Final direct SHA256 of the private retry proof equals the final strict receipt identity above. This is a real file hash check, not a Cargo rerun or a claim to have rehashed the entire freeze. Concurrent QA's source freeze remains its owner's evidence responsibility.

Planning deliverable complete. No blocker to handing off this plan; actual landing remains blocked on completed current QA, ONE independent gate APPROVE, and parent authorization. Task20 and Task22 remain incomplete; fixture acknowledgements do not prove database durability.
