# Task20c1 Native Actor Departure Evidence

2026-10-24. MAIN only: `C:\Users\leovo\Desktop\Programmieren\HostedPoker`.
Starting and final HEAD: `e235a31932f360fe8ffa3df707e49a3c298989c6`.
Product was clean initially; existing untracked planning/browser metadata was
preserved. No staging, commit, push, reset, worktree, manifest, dependency,
configuration, profile, flags or engine/solver algorithm changes.

## Delivered Boundary

Public `ActorHandle::depart_between_hands(&RoomHandle)` returns native
`commands::DepartureReceipt { revision, admin, released_balance }`.
`Message::Depart` contains only the existing session capability and reply.
The handle checks exact room identity; the actor rechecks current authenticated
membership. No player/successor ID, new wire command, schema or ownership claim
endpoint was introduced. `WouldOrphanRoom` is only this narrow native restriction;
the exhaustive codec maps it to existing `IllegalAction`.

Creator and successful new admissions record internal `presence_order` and checked
`next_presence_order`. Failed and idempotent admissions do not advance them.
Attach transfers both; settings replacement and native departure retain them.
Creator roster construction was extracted within creation.rs to keep the touched
creation function below the function-size bound, without changing grant policy.

Succession shares the existing authenticated weak-subscriber connected predicate
with wire seat metadata. It excludes self and minimizes connected class, actual
admission ordinal, then stable seat index. It never sorts UUIDs or reads session
creation timestamps to infer tenure. Non-admin self-departure preserves incumbent
authority; all remaining roles are persisted coherently with exactly one admin.

Eligibility requires no pending outcome, turn or engine actor and an underlying
Waiting/committed ResultDisplay phase. Administration-paused overlays on those
phases work without changing control. Live/pending/foreign/expired/absent/final
member rejection does not mutate ordinary room state or discard frozen outcomes.

The kernel precomputes revision, checked circulating subtraction and remaining
balances/seats. Under the owner mutex it verifies Running before calling the
approved engine release, verifies the exact returned balance, removes membership,
and publishes coherent roles/seats/value. It explicitly consumes the owner guard
before any recipient projection, transport operation or removed-member drop.
Remaining recipient snapshots are prepared before any departure updates are
queued. Unexpected release/invariant/projection errors propagate through dispatch
and run: no accepted native receipt, actor stops and closes its deliveries.
The removed member is retained through coherent publication and dropped outside
the owner lock before sending the accepted receipt. No member/SeatLease clones
are created by departure. There is no cash-out stats write or replacement grant.

Engine object, solver ownership, generation, at-rest turn, control, first-hand
marker, last result and previous positional anchors are not reset/reconstructed.

## Baseline And RED/GREEN

Read the departure contract, actual ownership decision, approved C0 review and
primitive evidence/contract, normative C4/C7/C8, actor/member/creation/admission,
settings/admin/transport/mailbox/owner/auth lease and existing scoped tests.

Commands used `rtk proxy`; Cargo gate timeouts were 600000ms.

- Unchanged focus baseline: `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test room_admin --test room_actor --test room_release --test room_admission --test room_settings_updates --test room_settings_service`, exit 0. Counts 9+12+9+8+8+5 = 51 passed, zero failed/ignored/filtered. Parent full baseline 411 is inherited C0 evidence, not an unchanged full run made here.
- API compile RED before product edits: `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test room_departure`, exit 101, one E0599 missing `depart_between_hands`, zero tests executed. This is compile RED, not a runtime assertion failure.
- Initial operation GREEN: same direct target, exit 0, 1 passed. Expanded direct target reached 6 then 7 passed. Final direct run: same command, exit 0, 7 passed/0 failed/0 ignored/0 filtered, 1.02s.
- Four new internal cases execute in the library suite. An intermediate `--lib actor_tests --test room_departure` command ran 11 actor unit tests but filtered all integration cases; this is not counted as integration evidence.
- Intermediate new-code compile/lint/format failures included missing cleanup error inference, example documentation placement/wording, Vec indexing, non-Send error temporaries and a test-fixture service lifetime. These were corrected without suppressions, old assertion changes or production fallbacks. No runtime departure test failure was hidden or removed.

## Final Gates

- `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml`: exit 0, 422 total passed = 415 executable tests + 7 doctests; zero failed/ignored/filtered.
- Repeated on final source: `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --quiet`, exit 0, same 422 counts. The existing zero-test binary group is not coverage.
- `rtk proxy cargo fmt --manifest-path backend/Cargo.toml -- --check`: final exit 0.
- `rtk proxy cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets -- -D warnings`: final exit 0.
- `rtk proxy cargo build --locked --manifest-path backend/Cargo.toml`: final exit 0.
- `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_departure_consumer`: final exit 0.
- `rtk proxy npm --prefix frontend run test`: exit 0, 239 passed across 10 files.
- Frontend `lint`, `typecheck` and `build` via `rtk proxy npm --prefix frontend run ...`: all exit 0; lint checked 42 files with no writes.
- Prescribed dynamically constructed executable with GIT_MASTER/rtk proxy: final diff whitespace check exit 0, HEAD unchanged. No staged changes were made.

All Cargo compilation used the existing backend/target and existing profiles.
The first frontend regression run overlapped the first broad backend run: its
existing Rust parity tests spawned Cargo helpers and printed build-directory lock
waits. No separate writer or target was introduced. Final backend tests, Clippy,
build and consumer were run serially after those helpers completed.

## Behavior Evidence

Seven room_departure integration cases prove actual native operation, not only
selector metadata: reverse authenticated guest UUID order versus admission,
joins before/after attach, idempotent rejoin, oldest-held transfer across two
departures, non-admin self-departure, foreign/repeated/orphan rejection, expired
authority, live pause-requested rejection, pending frozen request preservation,
exact numeric release and physical release, one revision, role controls and fence
reuse. The real socket case also performs committed departure and next-deal proof.

Four narrow unit cases prove connected-over-older-held/oldest-connected/held
fallback, seat-index tie, checked admission counter/idempotence/overflow, settings
replacement preserving role/order/counter followed by real Depart dispatch,
revision exhaustion before engine release, and post-release projection failure.
The fatal projection test runs the actual actor task and public native method:
the caller gets Closed rather than an accepted receipt, task returns Invariant,
delivery closes and owner is Stopped. Auth and DB cleanup precede assertions.

The consumer uses the same real auth/room fixtures and authenticated socket helper
as the tests. It opens two remaining-player sockets on an ephemeral server, with
four real guest identities admitted in reverse UUID order. The oldest held seat
loses to the oldest connected subscriber, which beats a younger connected one.
Every departure update observed at first transfer has exactly three seats, one
correct admin ID, the exact resulting revision and matching connected facts.
Owner seat admin bits agree; old admin pause/start deny and new admin
pause/resume/start accept. The old principal creates another room after receipt,
proving immediate global seat-fence reuse; the new reservation remains fenced.

After folds and exact fixture acknowledgement, the consumer releases the current
small-blind admin at 1990 with its exact physical inventory, preserving the
committed result and at-rest control. Connected successor gets real authority.
Remaining circulation is 4010. Next deal excludes seat2, retains result and
advances prior BB3 to BB1, button/SB3; exact commitments are [(1,20),(3,10)].
Fixture acknowledgement proves lifecycle ordering only, NOT real DB durability.

Final consumer output:

```text
native departure: revision 3; exact cashout 2000; oldest connected over older held/younger connected; WS role/connected coherent; old controls denied/new pause,resume,start accepted; global fence reused
exact fixture commit only: paused admin cashout1990 retains result; next BB 3->1/button-SB3; departed seat2 excluded; no DB durability claim
remaining-player authenticated WS observers closed; HTTP/WS server joined
actor joined; auth stopped; DB pool closed; registry, leases and temporary database dropped; native only, no wire leave or DB durability claim
```

Owned sockets are closed, server receives graceful shutdown and is joined (bounded
abort/join fallback on timeout), actor is aborted/joined, auth supervisor shuts
down, DB pool closes and fixture/registry/temp directory drop. Scenario errors
are retained until cleanup. Setup errors after actor start also join that actor.
No intentional panic/DB-poison fixture was added. Departing old-room sockets may
fail closed under current membership validation; no leave ACK/retirement handshake
or future per-delivery leave behavior is claimed.

## Size And Diagnostics

Read-tool physical totals below are conservative upper bounds on pure LOC; every
changed Rust file is <=249 physical lines and therefore <=250 pure lines. These
are not mislabeled as exact pure counts. Longest touched function is attach,
100 physical lines; release_member is 75. New consumer/scenario functions are
below 100 physical lines. actor_state gained only its single dispatch arm.

| Rust path relative to backend/ | Physical upper bound on pure LOC |
| --- | ---: |
| src/ws/actor.rs | 226 |
| src/ws/actor_departure.rs | 160 |
| src/ws/actor_departure_tests.rs | 202 |
| src/ws/actor_members.rs | 114 |
| src/ws/actor_state.rs | 249 |
| src/ws/actor_tests.rs | 235 |
| src/ws/actor_transport.rs | 143 |
| src/ws/codec.rs | 128 |
| src/ws/commands.rs | 147 |
| src/ws/creation.rs | 144 |
| src/ws/handle.rs | 157 |
| src/ws/mailbox.rs | 176 |
| src/ws/mod.rs | 42 |
| src/ws/ownership.rs | 144 |
| src/ws/presence.rs | 25 |
| tests/room_departure.rs | 146 |
| tests/support/departure_edges.rs | 150 |
| tests/support/departure_fixture.rs | 164 |
| tests/support/departure_scenario.rs | 206 |
| tests/support/departure_wire.rs | 105 |
| examples/room_departure_consumer.rs | 38 |

Architectural self-review: files retain narrow ownership responsibilities; no
new untrusted ID/balance authority, copied connection authority, unsafe, casts,
unwrap/expect or lint suppressions. No broad cleanup or engine reconstruction.
One creator-roster extraction enforces the requested function size bound.
Production failures are typed and owned phase matches exhaustive. Tests use
actual auth/engine/socket observations and existing mailbox/event barriers, no
new sleeps or unbounded polling.

Requested lsp_diagnostics on all 21 changed Rust paths in parallel batches after
edits, with retries on subsequently changed paths. Every request timed out
(30000ms daemon or MCP -32001), including the final example/creation/unit paths.
LSP is UNVERIFIED, not clean. Compiler, strict Clippy and tests passed instead.

A read-only explore audit ran as bg_ea1ea9dd; no second writer/Cargo owner was
delegated. Its proposed lock-drop/cancellation/ordinal-exhaustion blockers were
checked against actual code: the owner guard is consumed at drop(owner) before
projection, cancellation explicitly abandons only reply, and ordinal exhaustion
rejects before admission mutation. This is not independent gate approval.

## Precise Changed Paths And Limits

The 21 Rust paths in the table (prefixed backend/) plus this evidence file are
the complete intended change set. No frontend, wire DTO, engine, solver, auth,
DB, manifest, dependency or generated-contract files changed.

This is the explicit minimum Task21 prerequisite pulled forward to activate
Task20 native transfer, NOT full Task21 membership or parent Task20 completion
and NOT approval. Wire leave/admin wire activation, disconnect/expiry/rebuy,
mid-hand fold/all-in departure, final-seat release, empty30s policy, close,
tombstones, delivery redesign, failure-resume, DB coordination and UI remain out
of scope. Parent independent gate/acceptance remains the orchestrator's boundary.
