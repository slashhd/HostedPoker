# Task20c3 Actual Architecture Decision

Status: ARCHITECTURE AND PRIVATE TEST MIGRATION DECISIONS COMPLETE; NOT implementation or gate approval. MAIN baseline `4aa714742df8714cc7a12d1e63cb24d79a434543`; product unchanged when these decisions were recorded.

Provenance: actual Oracle `bg_e1d12dac` / `ses_e8818bad6ffe0JOBj8L2tKHNo9`, returned4m41s, confidence High. Parent retrieved the actual response and records its chosen contract here. Dedicated Plan route failed; the separate actual read-only fallback plan is `task20c3-plan.md`, not an invented dedicated Plan receipt.

## Chosen Receipt Capability

Keep public `SettlementRequest::acknowledge(self, OutcomeIdentity) -> bool` unchanged. Change the private one-shot payload to:

```rust
enum SettlementReceipt {
    Succeeded(OutcomeIdentity),
    Failed,
}
```

Add consuming `SettlementRequest::fail(self) -> bool`, the ONLY explicit failure signal. A dropped request, cancelled sender, wrong success identity or initial closed port remains unconfirmed settlement, not failure. Failed carries no identity, classification or database detail: the owned request is the correlation capability and the actor captures its expected identity.

Failed means the request attempt terminated without trusted success. All explicit failures are manually retryable after operator action, including a Task22-classified permanent conflict; this permits a new identical submission, not a promise recovery succeeds. Task22 owns classification and sanitized detail logging. It must not report failure while that attempt still owns active persistence work. Ambiguous actual commit is discovered as AlreadyCommitted by the CURRENT identical retry and acknowledged through that new request, never an old consumed callback.

## One Actor Tracker

Replace separate receipt/submitted fields with one private tracker in a cohesive `actor_settlement.rs` boundary:

| State | Retained data | Public state |
| --- | --- | --- |
| Idle | No tracked pending submission | Engine projection |
| InFlight | Expected identity and ONE receiver | Settling / Pending |
| Unconfirmed | Expected identity only | Settling / Pending; no manual retry |
| Failed | Expected identity only | PersistenceFailed / Failed with that hand ID; retry eligible |

The engine alone retains the authoritative frozen outcome. No second outcome cache. Each successful enqueue clones directly from `engine.pending_outcome().settlement()`, preserving full PendingOutcome equality, canonical bytes, identity/hash, frozen start/participants and results. No reconstruction from current membership, new hand, new award or new accounting.

No attempt token. The owned request and consuming one-shot ARE the attempt capability; an attempt cannot send a second terminal report after acknowledge/fail. Only the currently installed receiver is polled. Do not introduce a generic receipt bus or a SystemCommand::Storage ingress that can accept an old callback independently of this lifetime. Older-attempt success is not accepted through a retired capability. Cross-hand/repeated/after-commit reports have no live receiver and cannot mutate state. Internal tests must not manufacture impossible public double sends merely to require an attempt counter.

## Transitions

| Trigger | Valid precondition | Effect |
| --- | --- | --- |
| New engine pending outcome | New current identity | Existing hand transition submits once; InFlight; no extra submission revision |
| Drop/cancel | Matching active receiver | Unconfirmed; no revision or publication |
| Wrong success identity | Active receiver, received != expected | Unconfirmed; no commit, revision or publication |
| Explicit failure | Matching InFlight and current pending identity | Precompute checked revision, enter Failed, increment once, ordinary StateChanged |
| Authorized failed Resume | Failed and current pending identity matches | Precompute revision, queue exact clone, then InFlight, increment once, StateChanged |
| Retry explicit failure | Matching retry InFlight | Failed again, increment once, StateChanged |
| Exact success | Matching InFlight, expected == received == current pending | Precompute transition, commit once, clear tracker, apply queued pause, critical HandCompleted |
| No active/current matching capability | Stale/repeated or other outcome | No-op; never regress committed state |

Failure never calls commit_outcome, changes pending balances/commitments/inventories, prepares another hand or replaces last_result. Preserve prior acknowledged last_result even while a later hand is failed.

Waiting on a receiver must remain cancellation-safe under the actor's select loop: servicing an inbox read/control must not discard or move away the live receiver before its terminal receipt is actually selected. Reads remain responsive without awaiting database/network work.

## Q1: Pause Is Independent

- Failed-outcome Resume retries persistence ONLY; it never changes Running, PauseRequested or Paused.
- Pause while failed/in-flight keeps existing pending-hand behavior: Running becomes PauseRequested; existing PauseRequested/Paused is idempotent.
- On exact success, Running shows ResultDisplay; PauseRequested becomes Paused; Paused remains Paused.
- Removing a manual pause needs a second Resume AFTER commit.
- Pause under accepted close remains Closed.

## Q3-Q4: Coherent Visibility And Resume Order

Failed alone overlays public phase to PersistenceFailed. Native snapshot stays settling=true, turn=None. Shared wire_snapshot overlays BOTH phase and `SettlementStatus::Failed { hand_id }`; phase-only would be incorrect. Other tracker states use engine Settling/Pending. Existing DTO/schema shapes suffice; no generated change.

Successful retry acceptance immediately returns visible state to Settling/Pending at the new revision. No pending award/result is exposed.

Resume order: public handle checks room; actor authorizes current session/member/admin; ONLY if Failed take the narrow retry path even with pending close; otherwise enforce close intent and existing controls. Duplicate in-flight Resume returns Settling without close and Closed with close. Unconfirmed ordinary pending behaves the same. Rejections do not change revision.

## Q5-Q6: Nonblocking Atomic Retry

1. Validate current identity and precompute checked revision before side effects.
2. Clone the engine's frozen outcome and create the one-shot.
3. Capacity-one try_send BEFORE consuming eligibility, changing revision or publication.
4. Success installs InFlight and revision, notifies lobby, publishes wire state, then returns revision.

Full returns ActorError::Busy. Closed returns ActorError::Invariant. BOTH preserve Failed, close intent, revision and retry eligibility; these are command errors, NOT actor-fatal. Initial-submission Full/Closed behavior stays unchanged.

Overlay publication does not need a fallible owner-cache rewrite because seats/settings/balances are unchanged. Notify lobby and publish transport using established recipient isolation; no queued retry can later be reported rejected because of a fallible publication step.

Cancellation of an accepted/enqueued Resume reply does not undo authorization-at-dispatch, accepted submission, revision or publication. A subsequent Resume sees InFlight and cannot queue a duplicate. Failed authorization never reaches retry state changes.

## Close And Scope

Close intent survives every failure/retry. Exact success publishes critical HandCompleted first; the same-loop existing finalizer then emits RoomClosed at the committed revision, after releasing actual membership/fences. Native failed retry is the ONLY close-guard exception. No new gameplay start, close cancellation, normal Resume bypass or wire Resume activation.

C3 excludes actual SQLite writes/AlreadyCommitted lookup, shared coordinator/queue256, automatic retry timing/classification/logging and durable shutdown (Task22), membership/autonext (Task21/later integration), UI, schema/generated/dependency/config changes. Fixture success remains an ordering simulation, not database durability.

## Minimal Ownership And Proofs

Expected core: settlement_port.rs, new actor_settlement.rs, actor.rs, actor_state.rs, admin.rs, actor_transport.rs, commands.rs, mailbox.rs and mod.rs. Move settlement submission/completion responsibilities out of already-large actor_state; do not grow actor.rs or build a framework. Public runtime receiver plumbing and existing acknowledge callers should remain unchanged.

Proofs: tracker transitions and revision overflow; wrong/drop and structural terminal lifetime; port Full/Closed; exact commit once; identical full pending retry and authorization; manual pause/cancelled reply/repeated failure; coherent native/wire/lobby phase+Failed pair; prior last_result; close before/after failure and completion-before-terminal. Existing public wrong/drop/pending Resume tests remain valid and unchanged. Required private synthetic Storage-test migration is the remaining narrow clarification, not permission to weaken assertions or retain an independent receipt ingress.

## Historical Clarification Request

Original Oracle continuation for the narrow legacy test migration was attempted and returned Tasknotfound. Do not repeat direct30minute waits or invent a resumed decision. The main Q1-Q6 answer above is authentic and final; a fresh narrow read-only consultation may resolve only how to migrate old private synthetic Storage injection sequences under the consuming-capability contract. No C3 product writer is active until that clarification and the implementation scope are recorded.

## Actual Returned Private Test Migration Decision

Actual narrow Oracle `bg_9e702e09` / `ses_e87d4fb22ffemuqUgdAy1sOWY8`, returned2m31s, High confidence. This is a fresh focused follow-up after unavailable continuation, not a resumed context or implementation approval. It does not reopen Q1-Q6.

Chosen policy: migrate every private settlement test to the real owned SettlementRequest capability. REMOVE SystemCommand::Storage entirely, not merely make it more private. The actor select arm may call a private settlement handler directly, but expected identity comes from the currently installed tracker/receiver, with no independently enqueueable callback.

1. Retain the attach-returned settlement receiver in private cfg(test) Fixture instead of discarding it. Permit only receiving an actual queued request and driving/polling the actor's currently installed one-shot through the SAME production transition path. The fixture driver accepts NO identity, expected value or synthetic receipt.
2. Replace the old repeated/old synthetic-Storage sequence with reachable proofs: fresh fixture A exact-owned-ack commits once/revision increments once; driving again with no installed receipt is a no-op, including after starting the next hand. Fresh fixture B wrong-owned-ack retains pending/no-revision/no-award assertions and stops in Unconfirmed; exact success afterward on that consumed request is forbidden. Preserve stale old-turn assertion independently.
3. Add ONE compile_fail ownership example beside SettlementRequest: acknowledge/fail then another terminal report must fail as use-after-move. Together with no Storage variant, this proves repeated/cross-hand old callbacks have no executable ingress. Do not emulate impossible runtime double sends.
4. Split the private close-intent wrong-then-exact sequence: wrong-receipt fixture retains all controls rejected, !finalize_close, unchanged revision, exact pending outcome and settling assertions. A FRESH exact-receipt fixture recreates valid close/finishing flow and preserves commit-once/final-close/revision/empty-members assertions using its own live request. No exact success after wrong on the same capability.
5. Overflow proof must dispatch the NORMAL finishing action so a real request is submitted. Dequeue it, set revision MAX, acknowledge exactly, drive the installed receiver; retain overflow-before-commit/no-award, closed sink and stopped-owner teardown assertions.
6. Pure state arithmetic tests may supplement, NEVER replace these capability-driven actor proofs. No raw commit(expected,received) escape hatch. Existing PUBLIC wrong/drop, ordinary pending Resume and C2 whole-Turn timeout tests remain unchanged. Wrong/drop stay Unconfirmed and non-retryable.

This preserves all VALID behavior assertions while removing the obsolete synthetic ingress, rather than retaining compatibility solely for tests. Source/test scope and exact checks are recorded in task20c3-contract.md before a writer is dispatched.
