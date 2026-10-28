# C3 Run4 Independent Replacement Gate

Status: INPROGRESS
Opened UTC: 2026-10-28T07:15:11.0837544Z
Review deadline UTC: 2026-10-28T08:00:11Z (45 minutes; within run4 deadline 2026-10-28T15:12:57Z).
Reviewer is the sole Cargo owner for this review. Main checkout only; no source, index, HEAD, configuration, or lockfile edits authorized. Historical run3/provider-interrupted gate is INCONCLUSIVE, not approval. LSP remains known UNVERIFIED; no retry loop.

Final verdict, independent commands, source/evidence audit, and explicit Cargo release will be appended below.

## Phase 1: Context And Initial Integrity

Read Task20/current C3 items, complete architecture/contract/run4, commit plan, parent QA, whole-QA raw manifest and final sections, shared learnings/issues. No AGENTS.md found. Scope is C3 only, not full Task20 or durable storage.

Independent RTK-proxied commands exited 0: dynamic prefixed Git `--no-optional-locks rev-parse HEAD --abbrev-ref HEAD` returned master/4aa714742df8714cc7a12d1e63cb24d79a434543; `diff --cached --name-only` returned empty. Read-only encoded PowerShell audit at actual UTC 2026-10-28T07:16:20.7846286Z parsed all 394 manifest rows and computed actual SHA256: zero mismatches. All 42 commit-plan paths are unique, present and represented; fresh Git lists exactly 19 modified backend paths and 23 untracked Rust paths, matching G1-G9. No Cargo/rustc/Clippy/consumer processes found; RUSTFLAGS/CARGO_TARGET_DIR unset.

Independent pure-LOC calculation includes Rust attributes: retry249, edges248, close_progress250; maximum250 across all42. No source compression/edits. Historical244 is incorrect and superseded, not repeated as current evidence.

Core source audit so far: borrowed `receiver.await` in tracker wait preserves receiver across losing select branches; native retry dispatch authorizes before the sole failed-close exception; checked revision and nonblocking enqueue precede tracker/revision/publication changes. Full/Closed map to reply errors, not dispatch propagation. Paired wire overlay and native engine projection remain separate. Remaining source and independent execution are pending, not approval.

## Phase 2: Complete Source Audit

Personally read every current file in G1-G9 (all42, including all23 new paths), plus actor_close, public wrong/drop/read proof, Poker and Table owners. Inspected actual tracked fixture diffs. No blocking source finding.

- Receipt capability is consuming public fail/ack with private Succeeded/Failed payload. Completion fields are private to actor_settlement; repository search finds no SystemCommand::Storage ingress or synthetic completion constructor elsewhere. Private driver polls the installed actual attach receiver without identity arguments. Double-report doctest uses real imported SettlementRequest, then use-after-move.
- Wrong success/drop/initial closed remain Unconfirmed without revision or manual retry. Current expected identity and actual engine pending identity gate explicit failure/exact success. Failure does not touch engine balances, pending data, generation, hand or prior result. Exact success prepares transition before engine commit, clears tracker and applies queued pause once.
- Full/Closed/revision exhaustion are command reply errors before retry state mutation; dispatch remains serviceable. Cancellation proof polls actual public Resume, drops its reply, then dispatches accepted request and checks exactly one queued identical outcome. Expiry fixture retains original sole administrator through denial, then exclusively transfers role and publishes before healthy retry.
- PauseRequested survives storage retry and becomes Paused only at exact commit; separate postcommit Resume restores Running. Close intent/requester survive repeated failure; ordinary duplicates obey Closed, only authorized Failed retry bypasses close. Same-loop unchanged finalizer follows HandCompleted and releases real membership before matching RoomClosed at committed revision.
- Native and authenticated wire proofs compare saved first full PendingOutcome/canonical bytes/start/participants/results, not reconstructed expected output. Wire proof checks BOTH phase/status/current hand, recipient privacy, frozen accounting/prior result, fresh and unsolicited observations, HTTP/live lobby, rejected wire Resume, fence retention and terminal-before-release observation.
- Fixture/HTTP/socket extractions retain one resource owner with optional register/POST/phase facades. Actual diff moves C2 immediate-close scenario unchanged except imports; close_progress/deferred change imports only. No suppression, dummy reference or production debug API added. Cleanup is performed on scenario errors/panics/timeouts in new runners before success receipts; no process-death cleanup claim.
- G1-G9 total42 unique paths and23 explicit new paths are dependency/compile-coupling justified. Fifteen-path G5 migrates receipt, tracker, actor, overlays, dispatch and real-capability proofs together. G6/G8 module trees and G7/G9 consumers follow their actual dependencies. Prefix compilation remains deliberately NOT verified here; landing worker must prove it without frozen-source edits. Mixed platform plan remains excluded from evidence staging.

Representative traces audited: repeated fail/retry/exact success; pause before/during failure through separate unpause; close before/after failure through same-revision completion/terminal. Edges audited: wrong identity, dropped request, initial closed port, queue Full, retry Closed, checked revision overflow, duplicate in-flight control, expired/nonadmin/foreign authority, cancelled accepted reply, old-hand/no-receiver drive. Security review is scoped to changed auth/privacy/error boundaries, not a full campaign.

## Independent Execution 1: Library

Command: `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --lib`
Exit0; actual result: `93 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.02s` (test profile setup0.50s).
Own output explicitly includes all failure/retry edge, pause, close-before/after, exact-capability migration, overflow, accepted-cancellation and corrected-expiry cases. Also passed delivery FIFO/rebinding/authorization, lobby and runtime regressions. This is93 executed tests, not filtered-count inference.

Read actual production/private tracked diff and engine NLHE commit bridge/completion/publication neighbors: original public wrong/drop proof and whole-turn timeout semantics retained, engine unchanged; full private migration does not retain a hidden synthetic ingress. Original run3 gate artifact read only as historical context and remains untouched/INCONCLUSIVE.

## Independent Execution 2: Public Targets And Raw Evidence Audit

Command: `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test room_settlement_failure_native --test room_settlement_failure --test room_close`
Exit0; setup0.46s; actual room_close5 passed/1.11s, C3wire3 passed/0.60s, C3native5 passed/1.43s. Every result reports zero failed/ignored/measured/filtered. All five native names executed (identical retry, both pause timings, prior result, unauthorized/pending controls); all three wire names executed (second-hand prior result and both close timings); all five C2 names executed including other-principal legal wire progress.

Independent raw whole-QA parser at actual UTC2026-10-28T07:19:12.0383987Z exited0: non-doc458 passing across62 result suites,61 nonempty, zero anomalous results; separate docs8 passing including actual settlement_port compile-fail. Recomputed manifest aggregate B69F6E4429898230D310F916EF2B78DB6D14DE4A11603DEBD7161D488E379987 equals recorded aggregate. Personally read raw frontend10-file239-test list, strict/fmt/build exit0 outputs, all13 original consumer receipts and both wire/close repeat transcripts, not only summary prose. Parent QA separately documents all3 consumers on these same preserved bytes. These broad results remain verified predecessor evidence, not newly rerun full-suite/frontend claims.

Additional neighbors read: codec keeps wire Resume/Pause/Settings rejected; SessionLease current validity and principal membership comparison gate native actions; unchanged runtime owns receiver/retirement; unchanged wrong-receipt pause/pending Resume proofs remain intact.

## Independent Execution 3: Native Consumer

Command: `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_settlement_failure_native_consumer`
Exit0; dev setup0.43s. Personally executed public-library surface; actual raw receipts:

```text
fixture-only native: explicit fail, identical retries, exact success once; no DB durability; cleanup complete
fixture-only native: pause before failure survives storage Resume; no DB durability; cleanup complete
fixture-only native: pause during failure survives storage Resume; no DB durability; cleanup complete
fixture-only native: prior result retained until second exact success; no DB durability; cleanup complete
fixture-only native: forbidden retry and pending controls mutation-free; no DB durability; cleanup complete
```

## Independent Execution 4: Authenticated Wire Consumer

Command: `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_settlement_failure_consumer`
Exit0; dev setup0.43s. Personally exercised actual HTTP/TCP/WS through native control and authenticated observers. Actual raw receipts:

```text
native control + authenticated WS observations: AfterCommit; explicit failure, identical native retry, exact fixture receipt only; observed completion and terminal ordering; owned resources cleaned; no DB durability claim
native control + authenticated WS observations: BeforeFailure; explicit failure, identical native retry, exact fixture receipt only; observed completion and terminal ordering; owned resources cleaned; no DB durability claim
native control + authenticated WS observations: AfterFailure; explicit failure, identical native retry, exact fixture receipt only; observed completion and terminal ordering; owned resources cleaned; no DB durability claim
```

## Independent Execution 5: Adjacent C2 Consumer

Command: `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_close_consumer`
Exit0; dev setup0.43s. All5 actual scenario receipts and explicit progress teardown:

```text
authenticated Close: subscribed=true; ACK then RoomClosed; fence released; same socket lobby/new room; old room unavailable; native close/logout; sockets/server/runtime/auth/database cleaned
authenticated Close: subscribed=false; ACK then RoomClosed; fence released; same socket lobby/new room; old room unavailable; native close/logout; sockets/server/runtime/auth/database cleaned
authenticated deferred Close: pending=false; acceptance without terminal; exact fixture receipt only; HandCompleted before RoomClosed at same committed revision; all owned resources cleaned; no DB durability claim
authenticated deferred Close: pending=true; acceptance without terminal; exact fixture receipt only; HandCompleted before RoomClosed at same committed revision; all owned resources cleaned; no DB durability claim
A close ACK accepted at N+1; B waiting for unsolicited ordinary intent context
two-principal progress teardown: sockets/server/actor/runtime/auth/database cleaned
authenticated two-principal deferred Close: A ACK before intent update; B legal wire Fold accepted from delivered N+1 context; exact fixture receipt only; both HandCompleted before RoomClosed at same committed revision; membership gone before terminal; all owned resources cleaned; no DB durability claim
```

## Independent Execution 6: Whole-Backend Strict Static Gate

Command: `rtk proxy cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets --all-features -- -D warnings`
Exit0; actual `Finished dev profile [unoptimized] target(s) in 0.67s`. No warnings or suppressions added; includes existing facade callers and all examples/new proof roots.

## Independent Execution 7: Ownership Doctests

Command: `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --doc`
Exit0; actual8 passed, zero failed/ignored/measured/filtered,0.33s; setup0.46s. Actual settlement_port SettlementRequest line9 use-after-move compile-fail executed and passed alongside private SystemCommand access and six nominal-ID compile-fail proofs. This is an independently executed doc gate, not missing-API compilation substituted for behavioral RED.

## Independent Execution 8: Format

Command: `rtk proxy cargo fmt --manifest-path backend/Cargo.toml --all -- --check`
Exit0; no format differences emitted. Check-only; no formatting write performed.

## Independent Execution 9: All-Target Build

Command: `rtk proxy cargo build --locked --manifest-path backend/Cargo.toml --all-targets --all-features`
Exit0; actual openholdem-backend compilation and `Finished dev profile [unoptimized] target(s) in 1.61s`. Shared backend/target, no flags/cache overrides or dependency changes.

## Independent Execution 10: Original Pending/Administration Regressions

Command: `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test room_actor --test room_admin`
Exit0; setup0.45s; room_actor12 passed/4.59s and room_admin9 passed/2.38s, zero failed/ignored/measured/filtered. Actual named tests include responsive pending reads until exact receipt, wrong/dropped receipts unpublished, pending Resume mutation-free, wrong-receipt queued pause/nonretryability, live turn/timer preservation, stale contexts, cancelled accepted work, expired/nonadmin/foreign authority and generic-game pause.

Independent total:127 non-doc tests (93+5+3+5+12+9),8 doctests,13 executable consumer scenario receipts (5+3+5), strict all-target/all-feature Clippy, fmt check and all-target/all-feature build; all exit0. No failed product command or retry loop. RTK no-hook warnings are informational; no hook installed.

## Goal Breakdown And Constraint Compliance

| Criterion | Assessment | Specific evidence |
| --- | --- | --- |
| Explicit terminal failure becomes visible Failed without awards | ACHIEVED | actor_settlement.rs:140, admin.rs:29, actor_transport.rs:80; private/native/wire tests and own consumers |
| Authorized native Resume retries identical engine-frozen accounting | ACHIEVED | mailbox.rs:170, admin.rs:71, actor_settlement.rs:60; saved-first-outcome comparisons in native/outcome.rs:11 and wire/transitions.rs:29 |
| Single consuming capability/current receiver, exact commit once | ACHIEVED | settlement_port.rs:40/50, actor_settlement.rs:45/111; private migrated proofs, original wrong/drop tests and8 own doctests |
| Preserve pause and close/security/progress | ACHIEVED | admin.rs:78/115, actor.rs:193, actor_close.rs:41; both pause timings, both close timings, original administration tests and C2 progress consumer |
| Retry rejection atomicity and accepted-reply cancellation | ACHIEVED | actor_settlement.rs:69/74/83, actor_state.rs:58; six own private edge tests in93-library run |
| Coherent native/wire/lobby visibility and privacy | ACHIEVED | actor_transport.rs:70/80; wire/observations.rs:44/56/84/109 and own real authenticated consumer |
| Real capability-based proof/controlled sole-admin expiry | ACHIEVED | actor_tests.rs:122, actor_settlement_tests.rs:39; edges_tests.rs:235/246; own library execution |
| Shared fixture extraction with original C2 behavior | ACHIEVED | sole owners room_fixture/http_server/socket_transport; actual diff and own C2 tests/consumer, strict all-target gate |
| Frozen bytes, main only, no source/index/config/lock writes | ACHIEVED pending final receipt | initial394 actual hashes match; this artifact is the only written path; no Git mutator invoked |
| Full-QA evidence audited, not inferred approval | ACHIEVED | actual raw458+8 result audit,239frontend/10files and static/build/consumer/repeat transcripts; independent current tests/consumers above |
| Scope exclusions respected | ACHIEVED | codec.rs:89 still rejects wire controls; no engine/DB/schema/frontend/config/dependency delta; fixture-only labels retained |

## Manual QA Matrix And Evidence Audit

Artifact for every row: this gate file's named Independent Execution section, which records the actual command, exit and observed result; source manifest ties it to current bytes. No row depends on predecessor approval.

| Row | Real scenario/action | Expected | Observed | Verdict | Artifact |
| --- | --- | --- | --- | --- | --- |
|1| Native consumer, repeated explicit failure/identical retry | Identical saved outcome, exact success once | Assertions passed, first cleanup-complete receipt | PASS | task20c3-run4-gate.md, Execution3 |
|2| Same consumer, pause before/during failure | Storage Resume preserves pause; separate unpause | Both timing receipts and assertions passed | PASS | task20c3-run4-gate.md, Execution3 |
|3| Same consumer, prior result and denied controls | No premature result/award or unauthorized queue | Both receipts and mutation-free checks passed | PASS | task20c3-run4-gate.md, Execution3 |
|4| Wire consumer AfterCommit | Paired Failed/current hand, privacy, lobby and prior result | Actual authenticated WS/HTTP assertions and receipt passed | PASS | task20c3-run4-gate.md, Execution4 |
|5| Wire consumer BeforeFailure/AfterFailure | Intent/fences survive; exact completion before same-revision terminal | Both real-socket timing receipts and assertions passed | PASS | task20c3-run4-gate.md, Execution4 |
|6| C2 consumer5 adjacent behavior | Immediate/deferred terminal order, same socket reuse, legal other-principal progress | All5 receipts and progress teardown observed | PASS | task20c3-run4-gate.md, Execution5 |
|7| Private edge proofs through library | Full/Closed/overflow/auth/cancel preserve contracts | All named edge tests passed in93 | PASS | task20c3-run4-gate.md, Execution1 |
|8| Original public pending/administration targets | Wrong/drop remain unconfirmed/nonretryable; responsive reads/timers | All12+9 actual tests passed | PASS | task20c3-run4-gate.md, Execution10 |

## Context, Quality And Limits

Historical run1/run2 failures, expired run3 and provider-interrupted gate remain historical, not retroactive approval. Genuine typed-seam behavioral RED in task20c3-core.md observed Settling versus PersistenceFailed after actual request.fail, not merely absent API compilation. Current proof freezes correct accounting rather than pinning prose or synthetic identities.

Adversarial evidence audit: stale identities/turns and dirty-byte preservation are directly covered by own tests/hashes; cancellation/queue/auth denial are directly covered by own library and consumers. Misleading zero-test/success output was checked by actual raw count parsing (one empty main suite excluded); consumer receipts are after cleanup success. Malformed/injection input coverage belongs to verified full-QA auth/protocol/hostile-wire tests, not a new full security campaign. Timing evidence is finite full-suite plus two wire/close repeats and this independent run, not a stress guarantee. Existing bounds protect scenario/socket/HTTP operations; no forced process-kill cleanup proof. Historical temp39024 cleanup remains independently UNVERIFIED.

Maintainability: cohesive settlement tracker146 pureLOC; every candidate <=250 including attributes. Retry249/edges248/close_progress250 are warning-band limits: future growth should split responsibilities, not compress lines. No review-time refactor is requested. Public fail/Resume docs state terminality, pause independence and delivery-versus-processing semantics. Typed boundaries, exhaustive receipt/tracker handling and sanitized errors remain; no new secret/raw failure exposure, logging, retry framework, generic callback, attempt ID, duplicate cache or public debug seam.

Nonblocking landing limits: intermediate G1-G9 compilation/strict prefixes are source-reasoned only and MUST be independently proved by the authorized landing worker without source changes. All23 new paths require actual exact tracking checks after authorized commits. Current mixed plan delta must not be staged wholesale. No C3 commit is performed or authorized by this leaf reviewer; parent retains landing authority after final verdict.

LSP remains UNVERIFIED due documented timeouts, intentionally not retried/installed; successful Cargo checks are not relabeled LSP. Task21/22, actual DB durability/AlreadyCommitted/coordinator/backoff, full Task20/platform/startup/release readiness remain excluded.

## Verdict

Review conclusion: APPROVE, confidence HIGH, subject only to the final preservation receipt below matching these audited bytes. Blocking issues: NONE. No demonstrated goal, constraint or QA violation found. This is a fresh independent source/evidence/runtime verdict, not reuse of the interrupted predecessor's no-finding statement.

Final source/index/HEAD/process check and Cargo release are the only remaining operations.

## Final Preservation And Explicit Release

Last shell command: RTK-proxied EncodedCommand read-only PowerShell, dynamic prefixed Git `--no-optional-locks`; exit0. It rehashed every394 manifest row, compared the fresh entire nonignored product path inventory (not only previously named files), checked cached names, HEAD/branch, product `diff --check`, current Cargo/Rust/product processes, environment and review deadline. Actual output:

```text
finalManifestRows=394
currentProductPaths=390
addedRemovedOrChangedRows=0
aggregateSHA256=B69F6E4429898230D310F916EF2B78DB6D14DE4A11603DEBD7161D488E379987
indexSHA256=41F0C1187F9D218082954CC6FA7AE8BA2AD7BB8D75A52CCFD7CE50B55E6EAE52
HEAD=4aa714742df8714cc7a12d1e63cb24d79a434543
branch=master
stagedPaths=0
cargoRustProductProcesses=0
RUSTFLAGS/CARGO_TARGET_DIR=unset
Cargo RELEASED UTC=2026-10-28T07:24:11.4987948Z
No further commands in this review lane.
```

All390 product bytes plus4 Git control bytes match original full-QA manifest, including all42 candidate paths, index, HEAD/ref, Cargo/Git configuration and both dependency locks. No new/removed product path. No source, test, assertion, timeout, configuration, lock, index or HEAD edit; only this requested review artifact written. All consumers returned after their owned cleanup; no active Cargo/Rust/product executable remains. No reviewer-created server/process/script or worktree remains to clean. Historical temp39024 cleanup is still UNVERIFIED, independently of this successful teardown. No further shell/Cargo/source operations after the release above.

VERDICT: APPROVE
CONFIDENCE: HIGH
STATUS: COMPLETE / INDEPENDENT_C3_GATE_APPROVED
Blocking issues: NONE.
Final preservation condition satisfied; verdict is unconditional for this exact frozen42-path candidate and scoped C3 contract. Parent may proceed with its separately authorized landing discipline, including mandatory prefix validation/exact new-path tracking; this verdict does not stage/commit or certify those future operations. Completed within9minutes of opening and before both deadlines. No DB durability, fullTask20/fullplatform/startup/release claim.
