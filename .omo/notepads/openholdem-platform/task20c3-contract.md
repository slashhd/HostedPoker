# Task20c3 Typed Failure And Identical Resume Contract

Status: READY FOR BOUNDED IMPLEMENTATION, not implementation/review approval. Baseline MAIN `4aa714742df8714cc7a12d1e63cb24d79a434543`, C2 approved/landed, source baseline444backend/239frontend with strict gates and consumer5. No C3 product changes existed when this contract was recorded.

Execution status now PAUSED/BLOCKED after the recorded window expired. The settled design below remains valid, but it does not authorize further in-run work. A13-path partial draft is preserved uncommitted; current validation is WITHHOLD. Read task20c3-handoff.md and task20c3-recovery-validation.md before any explicitly fresh execution run; do not mistake this original READY heading for completed or newly validated implementation.

Current execution update: user explicitly authorized fresh run2 at2026-10-26T21:16:13Z,deadline2026-10-27T05:16:13Z,validation slice deadline22:46:13Z. See task20c3-resume2.md. The paused paragraph above describes run1 history. Resume begins with current-source validation only;newproofimplementation and approval are not inferred. No architecture replan or reset of run1 history.

Actual plan: task20c3-plan.md (explicit read-only fallback because dedicated Plan route failed). Actual architecture: task20c3-architecture.md, Oracle Q1-Q6 plus actual narrow private-test migration decision. Those decisions are authoritative; no unresolved cross-boundary policy remains. Parent recorded them BEFORE product editing.

## Outcome

An owned request may explicitly fail once. The actor preserves its frozen accounting and publishes coherent PersistenceFailed/Failed with that hand ID, while keeping reads responsive and awards withheld. Authorized native Resume submits the IDENTICAL engine-owned PendingOutcome, not a new hand or a reconstructed result, and changes visible state back to Settling/Pending only after successful nonblocking enqueue. Manual pause and close intent survive. Exact success alone commits once and, under close, orders HandCompleted before RoomClosed at the same revision.

## Fixed Semantics

- Private receipt enum is Succeeded(OutcomeIdentity) or unit Failed. Public acknowledge(self,identity)->bool stays unchanged; add consuming fail(self)->bool. No raw database errors, new classification enum or identity supplied to failure. Request ownership is the correlation capability.
- One private tracker: Idle, InFlight(identity+one receiver), Unconfirmed(identity), Failed(identity). No attempt token, second outcome cache, retry loop, queue or generic Storage callback bus.
- Dropped/cancelled/wrong-success/initial-port-closed reports are Unconfirmed, not failed or retry eligible; no revision/publication. Preserve actual inherited public wrong/drop and pending-Resume behavior.
- Explicit matching failure enters Failed at exactly one checked revision increment, ordinary StateChanged and lobby notification. Native settling remains true, turn none. Overlay BOTH phase and wire settlement; pure engine pending data and old last_result remain unchanged.
- Authorize current room/session/member/admin first. Failed Resume is the only path that may bypass accepted close. It retries storage ONLY and never changes Control. All other Resume behavior remains original.
- Retry validates current pending identity, precomputes checked revision, clones the frozen pending object, creates one-shot and try_sends capacity1 BEFORE state/revision/publication changes. Success installs InFlight, assigns revision, notifies lobby and publishes, then returns accepted revision.
- Retry Full -> Busy; Closed -> Invariant. Both are command errors, NOT actor-fatal; Failed/revision/eligibility/close remain unchanged. Initial submission behavior stays original. No fallible owner-cache rewrite after enqueue: balances/settings/seats did not change.
- InFlight duplicate Resume -> Settling without close, Closed with close; no extra request/revision. Unconfirmed behaves like ordinary pending. Cancellation of accepted Resume reply never undoes accepted work or permits duplicate enqueue.
- Pause during failed/in-flight follows existing pending behavior; Running -> PauseRequested, existing request/paused is idempotent. After exact success Running -> ResultDisplay, PauseRequested -> Paused, Paused stays Paused. A second post-commit Resume is needed to remove manual pause. Pause under close remains Closed.
- Exact success precomputes transition before engine commit, clears tracker, applies queued pause and publishes critical HandCompleted once. Existing same-loop close finalizer then closes at that committed revision. Failed/retry never clears close intent or calls prepare_start/commit_outcome.
- Receiver waits MUST remain cancellation-safe under select: processing inbox reads must not drop/move the installed receiver before a terminal report is selected. Only current installed receiver reports, no independently queueable completion command.

## Private Test Migration Is Required, Not Optional Compatibility

Remove SystemCommand::Storage. Retain the real settlement receiver in cfg(test) Fixture and use an identity-free fixture driver that only polls/drives the installed receiver through production handling. No synthetic report/expected argument, raw commit escape hatch or test-only storage ingress.

Old wrong-then-exact synthetic sequences split into fresh wrong and exact fixtures, preserving every valid control/pending/revision/close/commit assertion. Wrong terminal report is Unconfirmed and cannot later be corrected on that consumed request. Repeated-drive/no-receiver and next-hand no-regression use the actual capability lifetime. Add ONE ownership compile_fail example for double terminal reporting. Overflow uses normal finishing action/real request BEFORE setting MAX, then exact acknowledgement and installed-receiver handling; all no-award/fatal teardown assertions stay. Keep public wrong/drop/pending Resume and C2 whole-Turn timeout cases unchanged.

## Bounded Delivery Slices

Run2 proof allocation refinement (no runtime-policy change): the core/native baseline is now strict-clean with447backend/108focused/docs8 and existingconsumer5. Missing proofs may be authored in three DISJOINT lanes. Private tests own only actor_tests.rs module registration and new actor_settlement_retry_tests.rs/actor_settlement_edges_tests.rs. Public native proofs own new room_settlement_failure_native.rs, tests/settlement_failure_native/ and room_settlement_failure_native_consumer.rs instead of growing room_admin.rs/admin_failure helpers. Authenticated wire proofs own new room_settlement_failure.rs, tests/settlement_failure_wire/ and room_settlement_failure_consumer.rs. Native/wire writers initially write source only and DO NOT run Cargo until parent handoff; private-test writer owns Cargo with --lib only. No broad fmt/all-target gate while other proof files are being written. After all source is ready, validation is serialized on the single shared target. Existing core production behavior remains frozen; a discovered semantic failure must stop/report before a separate bounded fix. This authorizes only proof files, not new production behavior or architecture replanning.

### A: Cohesive Core And Native Proof

One writer owns the coupled receipt/tracker/actor/admin/paired-overlay change and private/native proofs. It must deliver a fully implemented native failure/retry path, not no-op hooks or placeholders. Source changes remain uncommitted until slice B and the complete independent gate pass.

Core exact edit allowance:

```text
backend/src/ws/settlement_port.rs
backend/src/ws/actor_settlement.rs (new)
backend/src/ws/actor.rs
backend/src/ws/actor_state.rs
backend/src/ws/admin.rs
backend/src/ws/actor_transport.rs
backend/src/ws/commands.rs
backend/src/ws/mailbox.rs
backend/src/ws/mod.rs
```

Private/native proof allowance (create only files actually needed):

```text
backend/src/ws/actor_tests.rs
backend/src/ws/actor_close_tests.rs
backend/src/ws/actor_departure_tests.rs (ONLY existing Fixture destructuring glue for retained receiver; assertions/behavior unchanged)
backend/src/ws/actor_settlement_tests.rs (new)
backend/src/ws/actor_settlement_retry_tests.rs (new)
backend/tests/room_admin.rs
backend/tests/support/admin_failure.rs (new)
backend/tests/support/admin_failure_cases.rs (new, only if cohesive size split is needed)
backend/examples/room_settlement_failure_native_consumer.rs (new)
```

The native consumer is a real public-library driver of the new capability, not a production route. Its helper is shared with actual native integration tests where practical; error/timeout cleanup must happen before propagation. Existing private Fixture may retain its receiver and have minimal helpers/visibility changes only under tests. No global public fixture/debug escape hatch. Additional product path needs parent approval BEFORE editing.

### B: Authenticated Wire/Lobby/Close Proof

After core APIs compile and native state is coherent, a disjoint proof writer owns a focused new real-WS integration target, small support helpers and public socket consumer. It must exercise the native control through real authenticated socket observations, not activate wire Resume. Expected exact allowance is:

```text
backend/tests/room_settlement_failure.rs (new)
backend/tests/support/settlement_failure_wire.rs (new)
backend/tests/support/settlement_failure_wire_edges.rs (new, if needed)
backend/examples/room_settlement_failure_consumer.rs (new)
```

Reuse existing Http/Table/socket/auth/database owners; no edits to the already249-pure-line close_progress helper or C2 delivery/finalizer. No core production edits in B without a new demonstrated failure and parent scope decision. Core owns Cargo until its explicit handoff; B must not introduce half-written targets during broad all-target gates. Sequential delivery is acceptable for that dependency. No commit between slices.

## Required Evidence

1. Genuine behavioral RED for missing failure visibility and/or failed Resume after minimal typed seam compiles; missing fail API compilation is only API-design RED, not the sole behavior proof. Do not fake failure by wrong identity/drop, mutate engine accounting, pin source text or weaken expectations. Leave no stub/placeholder in the delivered core.
2. Idle/InFlight/Unconfirmed/Failed transitions, explicit versus wrong/drop, current capability only, no-receiver no-op, old-hand identity rejection and exactly-once commit. Ownership compile_fail must fail for use-after-move, not an undefined symbol.
3. Failed reads responsive, no turn, exact pending stack/inventory/commitments/pot/reveals/recipient data, old committed last_result preserved for a failed second hand.
4. Retry equals the INDEPENDENTLY SAVED first request in full PendingOutcome, canonical bytes, identity/hash, frozen start/participants and results; exactly one request. Repeated failure/retry remains identical. No new hand/award before exact success.
5. Native non-admin/foreign/expired admin denial is mutation/enqueue-free; cancellation of accepted reply preserves one submission. Retry queue Full/Closed and checked revision failure preserve eligibility/data/close/revision exactly. Preserve existing ordinary pending controls.
6. Manual pause before/during failure/retry preserved through commit; storage Resume never lifts it. Second between-hand Resume can unpause after genuine exact success.
7. Wire phase and Failed{hand_id} agree on unsolicited and fresh snapshots; lobby phase agrees; retry is Settling/Pending. No raw failure data or frozen outcome is serialized. Recipient privacy/pending balances/prior result remain exact.
8. Close-before-failure and close-after-failure preserve intent and fences until exact success. Eligible failed retry passes only the narrow exception; duplicates obey Closed. HandCompleted precedes matching RoomClosed at one committed revision; assert membership absence AFTER observing terminal, not after completion.
9. Actual native and real HTTP/WS consumers print explicit trusted-fixture-only/no-DB-durability receipts and complete owned success/error cleanup. No sleepers, detached tasks, public debug endpoints or unbounded waits.
10. Focused existing/new cases, all locked backend tests, strict all-target Clippy, fmt and build; frontend tests/lint/typecheck/build without edits. Baseline444/239 are comparison data, not fixed future counts. Attempt changed Rust diagnostics once and record known timeout as UNVERIFIED, never clean; no installation/config workaround.
11. Freeze exact candidate hashes and write QA per phase DURABLY. ONE strong independent artifact-first gate performs its own source audit/focused/manual checks, writes an actual verdict, then parent authorizes exact-path atomic commits. No fake Oracle continuation or inferred approval from earlier C2.

## Scope Exclusions And Ownership

Task22 owns real SQLite writer/AlreadyCommitted lookup, classification/logging, shared queue256, automatic waits/retry budget and durable shutdown. C3 has no database success fabrication, actual durability claim, new coordinator/cache, Task21 membership/autonext, wire Pause/Resume/Settings activation, UI, engine/rules/chips changes, schema/generated/dependency/config changes, timer/clock/FIFO redesign or full Task20 completion.

Do not edit auth, DB, engine, runtime, registry, C2 finalizer/delivery or frontend to paper a test. Existing public acknowledge consumers and runtime Receiver<SettlementRequest> plumbing stay unchanged. Keep files<=250 actual nonblank/noncomment lines and functions within strict Clippy limits; physical line counts are not pure-LOC measurements. Prefer the one cohesive settlement module; if an extra production split is truly necessary, report first. No numeric attempt ID, speculative fallback or legacy receipt bus.

Parent-owned plan/state/evidence metadata is separate from product scope. Use MAIN and RTK, preserve `.cargo/config.toml` and the one shared target, no RUSTFLAGS/alternate target/installs/worktrees/config changes. No stage/commit/push by implementation writers. Durable artifacts must name exact changed paths, actual commands/exits/counts, remaining limits, owner cleanup and source freeze before claiming completion.
