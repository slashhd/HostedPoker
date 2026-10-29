# Task20d2 Contract Recovery

Status: READY FOR IMPLEMENTATION CONTRACT ONLY, after the appended user decision
and continuation. Historical BLOCKED verdict below is preserved; this is not an
implementation, test, independent-gate or landing approval.

Scope: recover the wire settings implementation contract only. No product, test,
configuration, index, or other metadata changes are authorized in this consultation.
Expected workspace: MAIN at C:/Users/leovo/Desktop/Programmieren/HostedPoker.
Expected HEAD supplied by the parent: 58c7fe1 (not independently checked; no Git).

The previous consultation produced no available artifact. Its uncertainty is not
waived. This document will be updated incrementally from source and normative
contract evidence, and will conclude READY, BLOCKED, or INCONCLUSIVE explicitly.

Timing: local UTC opening observation 2026-10-28T17:54:06.2039208Z; consultation
deadline 2026-10-28T18:24:06Z (30 minutes). Parent checkpoint deadline:
2026-10-28T21:51:27Z. No background worker was started by this consultation.

## Evidence And Findings

- Phase 1 verified C-4/C-6 and task20d2 in the actual plan, plus the current
  task20d1-delivery receipt and shared learnings/issues. Sole-current-admin,
  pre-first-hand edits and reassignment of only that admin's initial grant are
  fixed policy, not a new question. Pause/Resume is closed scope.
- Native runtime/settings.rs already checks startup lifetime, typed actor/member
  identity and registry Arc identity, retains a global admission-job permit,
  performs advisory actor eligibility, prepares a custom solver off-runtime,
  then rechecks startup lifetime and submits PreparedSettings to the actor.
  Preserve this public API and its pre-enqueue cancellation contract.
- Runtime ownership Entry does not retain ActorHandle. HTTP create returns only
  the admission identity and discards CreatedRoom.actor. WsState has no service
  capability. codec currently rejects UpdateSettings as IllegalAction.
- actor_settings.rs checks current admin and close intent before policy, computes
  the next revision before constructing/replacing state, preserves seat index,
  participant identity and admin role, publishes settings/seats/circulation under
  the owner lock, drops the old engine, then notifies lobby/room subscribers.
- Delivery.push is NOT identity-bound. Delivery.bind/mark_closing/finish_close
  and Binding.authority distinguish active, intentional retirement and stopped
  owners. Any delayed wire-settings completion needs an incarnation/binding
  guard; merely retaining Arc<Delivery> is insufficient after a socket rebind.
- Source inspection continues for terminal ordering, job lifetime, shared input
  conversion and exact integration/test ownership. Status remains INCONCLUSIVE.

## Phase 2: Verified Terminal Boundary

The preceding INCONCLUSIVE bullet is an intermediate checkpoint, superseded by
the explicit BLOCKED verdict below. Source access succeeded; this is a contract
question, not a tool-access failure or a recovered Oracle approval.

- Plan C-6, lines 76/82/108, defines resulting-revision command results and
  critical FIFO acknowledgements, with no durable private replay.
- task20c-architecture.md, lines 29-37, and the approved
  task20c2-intentional-close-contract.md, invariants 4-8, guarantee rejection of
  messages ALREADY ACCEPTED INTO THE ACTOR INBOX before terminal publication.
  They preserve already-authorized queued acknowledgements on intentional
  retirement. Neither defines a service-admitted, still-preparing wire command.
- actor_close.rs:61 drains the inbox synchronously. Lines 62-77 then mark known
  bindings Closing, publish IntentionalClosed, release member leases, and enqueue
  RoomClosed. There is no pending service-job completion record in the actor.
- actor_drain.rs:41-48 produces correlated rejected wire results at self.revision
  only for requests present in that closed inbox. Native ReplaceSettings replies
  are also rejected, but a future preparation has no final message there yet.
- actor.rs:193-195 exits normally immediately after successful finalization.
  runtime/ownership.rs:25-49 preserves the tombstone and removes registry/code
  entries. Consequently a later preparation cannot ask the retired actor to
  produce a final current-revision result.
- delivery.rs:65-78 has an unqualified push. finish_close retires the binding to
  Unbound; a healthy socket can bind a different room before reading its old
  queued ACK/terminal. delivery_rebind_tests.rs:145-170 explicitly preserves
  old ACK -> old terminal -> new snapshot FIFO. Delayed settings completion MUST
  NOT use bare push to append an old result after that terminal/new binding.
- Fatal stopped ownership, missing membership, poisoned owner, expired/revoked
  sessions, closed sockets and queue overflow already have fail-closed delivery
  semantics. delivery_close_tests.rs covers those separately. They do not settle
  what a HEALTHY socket should receive for an un-enqueued background settings job
  when normal intentional close wins.

## First Unresolved User-Visible Decision

An authenticated sole admin submits valid custom settings; a bounded service job
is admitted and passes advisory eligibility, but is still preparing its solver.
Close then overtakes it, is accepted, and the otherwise healthy socket receives
RoomClosed. Preparation subsequently completes, possibly after the same socket
has bound a new room.

There are two materially different contracts, neither explicitly selected by the
accepted native-settings or intentional-close contracts:

1. Register the pending wire completion with the actor before preparation, so
   close rejects it at the exact final close revision BEFORE RoomClosed. The
   worker remains supervised until cleanup, and its eventual candidate is
   discarded without another reply or mutation.
2. Treat pre-enqueue job admission as outside the inbox reply guarantee: normal
   intentional retirement may suppress that job's final CommandResult. The
   worker still cleans up, and its candidate/result must not reach a new binding.

The first is recommended because it preserves a conclusive correlated response
on a healthy socket without delaying close for solver work. The second is a
smaller transport integration but expands the class of unanswered requests.
Selecting either is externally visible, not merely choosing a Rust type or a
helper function. The instruction to stop on uncertain aim/strategy therefore
applies. No policy was selected or implemented by this recovery.

### Exact User Question

When Close overtakes a wire settings job that has been admitted but has not reached its final actor enqueue, should the healthy socket receive a correlated rejection before `room_closed`, or may that settings request end without a `command_result`? I recommend the former: register one bounded pending settings completion with the actor, reject it at the final close revision without waiting for the solver, and discard the late prepared candidate.

## Settled Constraints To Preserve On Resumption

- Preserve RoomService::update_settings(actor, member, settings) and its typed
  consumers, including raw manually attached actors used by native tests. Do not
  make that existing API depend on production Entry lookup. Add an internal
  production-only lookup facade instead of breaking the signature.
- Production Entry should retain ActorHandle<NlheGame> alongside the matching
  room Arc/incarnation already represented by Retirement. Lookup checks the
  authenticated registry membership and exact registry Arc, runtime liveness,
  and exact entry lifetime, clones the typed destination, and releases all
  runtime/registry/owner locks before await. No downcast or client-selected actor.
- The actual local job owner must be RoomRuntime, not the socket read future or
  a fire-and-forget spawn. Admission must synchronously try the room's single
  preparation slot and existing registry.jobs limit (128); saturation is Busy,
  using the existing RateLimited wire vocabulary. Start/join/close remain free
  to overtake advisory eligibility. No unbounded task or waiting queue per frame.
- Existing chip_service.rs owns one WORKER permit inside spawn_blocking and
  shared solver-cache residency. Reuse this resource path; no synchronous solver
  work in actor/read loop and no new cache/dependency. Native cancellation keeps
  the blocking worker permit, but its outer job permit can be released when the
  future drops. That native behavior alone is NOT proof of the stronger wire
  job ownership requirement: the wire supervisor must retain its room/global
  permits and owned work through actual worker completion, including disconnect,
  revocation, owner Drop and shutdown. Do not abort/drop a wrapper and falsely
  report that its still-running blocking work has been joined.
- Job admission is NOT CommandStatus::Accepted. A successful wire result is
  emitted by the final actor operation only after replace_settings succeeds,
  at its returned/applied revision. No revision captured during precheck or
  sampled later from a new snapshot can substitute for that revision.
- Generic Operation<PlayerAction>/WireRequest cannot hold PreparedSettings<Engine>.
  Use a private engine-typed settings completion request under Message<Engine>,
  carrying the prepared candidate OR a typed preparation failure plus the
  command/session/exact-bound-delivery context. Reuse check_settings and
  replace_settings; no serde_json::Value, generic callback bus or second mutation
  authority. Actor dispatch and close-drain must cover the variant exhaustively.
- For a live final operation, recheck current session/member/admin first, then
  close/settlement/sole-member/lifetime-first-hand guards, then preparation
  failure/candidate. Thus stale authorization cannot be hidden by a solver or
  conversion error. A preparation failure needs a correlated rejection at the
  actor's current revision, not a fabricated revision or bare uncorrelated Error.
  Parse failures before a valid envelope remain the existing InvalidMessage path.
- Native pre-enqueue cancellation remains non-mutating; once a native mutation
  enters the inbox, reply loss does not undo it. The wire job admission/cancel
  state machine must be explicitly completed after the question above is settled;
  no claim is made that socket disconnect and service-job cancellation are the
  same event. Revocation/expiry must still win final actor authorization and
  delivery. Runtime shutdown must join owned local settings work before returning.
- WsState currently has only auth/registry/policy/budgets. Production composition
  must explicitly receive the same RoomService as the HTTP mutation router.
  Keep an explicitly documented raw/generic-actor transport constructor for fake
  and manually attached test actors; do not silently configure a production
  router with a no-op settings capability. main.rs is still a foundation binary,
  not an existing application router to pretend has been wired.
- Extract and reuse the DTO-to-RoomSettings conversion currently inside
  api/room_mutations/input.rs: Numeric requires visuals disabled; Automatic has
  no custom template; Custom preserves the exact template; timers map exactly;
  RoomSettings::parse enforces current names/layout/bounds and fixed custom
  buy-ins. Do not introduce a new DTO, schema, frontend validator or dependency.
- actor_settings.rs already preserves identity, stable seat index, role, retained
  auth seat lease and chronology, replaces only the sole admin's initial grant,
  atomically publishes settings/seats/circulation/revision, drops the previous
  engine/solver lease, then notifies lobby and room subscribers. Its permanent
  hand marker is tested even with a fresh Waiting engine; do not weaken it.

## Path And Ownership Boundary

The ONLY authorized write in this recovery is:
`.omo/notepads/openholdem-platform/task20d2-contract.md`.

No implementation allowlist is approved while BLOCKED. These exact inspected
paths are the dependency inventory for closing it, not permission to edit them:

- Runtime/lookup/preparation: backend/src/ws/runtime.rs;
  backend/src/ws/runtime/ownership.rs; backend/src/ws/runtime/settings.rs;
  backend/src/chip_service.rs.
- Wire capability/routing: backend/src/ws/handler.rs;
  backend/src/ws/connection.rs; backend/src/ws/codec.rs;
  backend/src/ws/transport.rs; backend/src/ws/mod.rs.
- Typed completion/final authority: backend/src/ws/commands.rs;
  backend/src/ws/mailbox_settings.rs; backend/src/ws/prepared_settings.rs;
  backend/src/ws/actor_settings.rs; backend/src/ws/actor_state.rs;
  backend/src/ws/actor.rs; backend/src/ws/actor_transport.rs.
- Terminal/binding: backend/src/ws/actor_close.rs;
  backend/src/ws/actor_drain.rs; backend/src/ws/delivery.rs;
  backend/src/ws/delivery_binding.rs; backend/src/ws/ownership.rs.
- Shared input: backend/src/api/room_mutations.rs;
  backend/src/api/room_mutations/input.rs; backend/src/ws/settings.rs;
  backend/src/protocol/dto/settings.rs (DTO is read-only dependency).
- Existing composition points: backend/tests/support/http_server.rs;
  backend/examples/room_http_consumer.rs;
  backend/examples/room_settings_service_consumer.rs. Raw/fake constructor
  consumers were enumerated by source search and must stay compilable.
- Existing proof anchors: backend/src/ws/runtime/settings_tests.rs;
  backend/src/ws/actor_settings_tests.rs;
  backend/src/ws/actor_close_drain_tests.rs;
  backend/src/ws/delivery_close_tests.rs;
  backend/src/ws/delivery_rebind_tests.rs;
  backend/tests/room_settings_service.rs;
  backend/tests/runtime/settings_worker.rs;
  backend/tests/runtime/settings_authority.rs.

New module/test names and an exact proposed product allowlist must be frozen only
after the chosen terminal obligation determines whether actor-owned pending
completion registration is required. Do not turn this inventory into a blanket
allowlist or introduce unreachable half-feature hooks. One implementation owner
must serialize runtime/transport integration; no other mutator was launched here.
Keep every changed Rust file <=250 attribute-inclusive pure LOC; existing
clippy.toml fixes <=3 arguments and <=100 function lines. Split by responsibility
instead of adding lint exemptions. No config/manifest/lock/schema edits expected.

## Required Fulfillment Matrix (Not Executed)

| Behavior | Required proof on implementation |
| --- | --- |
| Numeric/automatic/custom wire update | HTTP-created production room, genuine authenticated socket, exact single final Accepted and applied revision; no native actor handle supplied by client/test routing |
| Exact replacement | Stack, inventory value/counts, numeric absence, fixed custom bounds, roles, stable index, identity/code, membership fence and coherent lobby/room publication |
| Invalid input/authority | Malformed wire/bounds/templates, Numeric+visuals, non-admin, foreign registry/room/incarnation, expiry; unchanged grant/config/revision and final auth precedence |
| Frozen eligibility | Second member and permanent first-hand marker reject; no other-player stack reset or revived settings window |
| Admission limits | One admitted preparation per room, shared global jobs and custom-worker/residency Busy, all permits retained until their actual owned work ends |
| Overtaking races | Barrier-held preparation with join/start/close; authoritative final rejection without mutation; close outcome depends on the unanswered question |
| Responsiveness | Barrier-held custom solver while real reader processes snapshot/control frames and heartbeat pongs; actor remains responsive |
| Completion/cancellation | No premature Accepted; native pre-enqueue cancellation unchanged; enqueued mutation survives reply loss; explicit wire disconnect/revocation/expiry behavior |
| Terminal/new binding | No old protected state or result after terminal/new binding; old already-queued ACK/terminal/new snapshot FIFO preserved |
| Local lifecycle | Owner Drop and shutdown during precheck/worker/final enqueue; no runtime pinning, orphan task, early permit release or leaked candidate solver lease |
| Failure revision | Solver/conversion failure and final authority rejection correlate to command at actual serialized current revision; unavailable actor never causes invented revision |
| Compatibility | Raw/fake WsState consumers, native settings APIs, Pause/Resume/Close, HTTP input conversion and current C3 receipt proof unchanged |

Barrier tests must use explicit entered/release/completed signals, not sleeps.
Actual HTTP+WS consumer must use owned teardown (sockets/server/room jobs/actors,
then auth/database), and preserve existing consumer receipts. Those are future
verification obligations, not test outcomes from this consultation.

## Final Verdict And Verification Boundary

BLOCKED at 2026-10-28T17:57:44Z local UTC checkpoint, within the 30-minute bound.
Stop development and present the exact two-sentence question above. This is the
first unresolved externally visible contract; other implementation details have
not been promoted to a complete READY design in its absence.

Actual verification was direct source/contract/test inspection only. No product
files, tests, configuration, plan, index or other notepads were edited. No tests,
builds, Cargo/npm, Git/worktree operations, LSP retries or installs were run.
Known LSP results remain UNVERIFIED. Expected HEAD/clean index/no other worker
are parent-provided preconditions, not independently certified by this read-only
contract recovery. Task20d1 is preserved; no Task20d2 implementation or approval,
Task21/22 work, persistence guarantee or full-application shutdown claim is made.

## User Decision And Authorized Continuation

The user answered the exact question above: "Yes, give a rejection, we don't just
want the user to go quietly into the dark." This instruction was supplied
verbatim in the continuation delegation and is reflected in the current plan's
Task20d2 resolution. It selects option 1, not silent cancellation on healthy
intentional closure. The original BLOCKED consultation remains historically
correct; this is a subsequent resolution, not retroactive approval.

Parent resumption: 2026-10-28T18:06:59Z, fixed checkpoint deadline 22:06:59Z.
This continuation's local opening observation: 2026-10-28T18:10:13.1612096Z;
20-minute consultation deadline: 18:30:13Z. Expected unchanged product baseline:
58c7fe1ca2904afd0d8398b498f1153ea040c056 in MAIN, parent-provided, no Git probe.

Selected invariant: an admitted settings operation overtaken by Close produces
exactly one correlated rejected CommandResult on a healthy authorized delivery
BEFORE RoomClosed, at the actor's actual serialized rejection revision, without
waiting for preparation. A late candidate is discarded and cannot mutate state,
produce a second result, or reach a subsequent binding. The next sections will
specify the implementation contract; product implementation is still forbidden
in this consultation.

## Final Implementation Contract After The Decision

This section supersedes the unresolved alternatives and provisional inventory
above. The user-facing close obligation is now fixed. The mechanisms below are
concrete engineering choices to implement it, not additional policy questions.

### 1. Authority, Lookup And Production Composition

Keep the public native API `RoomService::update_settings(actor, member, settings)`
and its existing cancellation behavior unchanged, including manually attached
typed native actors. Do not route that API through the new production lookup.

Add `actor: ActorHandle<NlheGame>` and a one-per-room wire-settings semaphore to
runtime `Entry`, initialized during the existing successful create/attach path.
The entry's Retirement already holds its exact room Arc. A small matching method
compares both identity and Arc identity with the registry-resolved RoomHandle.
The internal facade accepts authenticated delivery plus room/incarnation and
settings intent, never an actor supplied by a client. Resolve membership using
the existing registry; release registry/owner guards. Remove finished worker
handles under the runtime lock and join them after releasing it. Reacquire the
runtime lock, check startup liveness, matching entry and running actor, and clone
the typed handle. No unsafe casts, downcasts or alternate
registry are permitted. No lock crosses an await or worker join.

Add production constructor `WsState::with_rooms(rooms: RoomService, policy)`;
derive its registry and auth from that service, so mismatched services cannot be
combined accidentally. Preserve `WsState::new(auth, registry, policy)` as an
explicitly documented raw/generic-actor transport constructor without production
settings preparation. Its UpdateSettings rejection remains explicit IllegalAction,
not a successful no-op. Production HTTP+WS compositions listed in the allowlist
must use with_rooms with the SAME service given to room_mutations::router.
main.rs remains outside scope: it currently has no application composition.

codec receives WsState rather than adding a fourth dispatch parameter. All
existing commands continue through the current registry/transport path; only
UpdateSettings calls the internal settings facade. No solver await, worker await,
or task spawn per unadmitted frame is added to connection::read.

### 2. Bounded Admission And Its Linearization Point

The per-room limit is one runtime-owned WIRE settings operation, including its
still-running cleanup after a terminal rejection. The public native API retains
its existing budgets and cancellation contract; it does not acquire this new
wire-only slot. Native and wire preparation share the existing global jobs and
custom-worker/cache limits, and all mutations still serialize through the actor.

For a valid parsed UpdateSettings envelope:

1. Resolve the session-bound RoomHandle and exact production entry; bind Delivery
   using the existing authority check. Cross-field conversion is bounded cheap
   work and returns a typed candidate-or-error; it does not run a solver.
2. Synchronously try the entry's one-slot semaphore and registry.jobs (128).
   Reap completed wire worker handles before testing the bounded record capacity
   (also 128). Saturation rejects immediately with Busy/RateLimited. No waiting
   queue or unbounded task list is introduced.
3. Construct one private BeginWireSettings request, its one-shot prepared-result
   channel, cancellation/start controls, and an Arc-owned pair of acquired job
   permits. The request owns one permit-guard reference. The prospective worker
   owns another. Neither reference contains a strong runtime State Arc.
4. Under the short runtime lock, recheck stopped state and call the typed actor's
   nonblocking try_send. SUCCESSFUL ENQUEUE OF BeginWireSettings is the service
   admission linearization point. This is not CommandStatus::Accepted. Before
   this point there is no admitted asynchronous work and normal codec Error is
   used on failure, without inventing a room revision.
5. Only after successful enqueue may custom worker work be launched and its
   owned handle installed in the bounded runtime record collection, still in
   that short critical section. The worker cannot compute until the actor's
   precheck opens its start gate. A close racing registration therefore sees
   either the queued Begin request or the active pending record, never an
   untracked service job. A thread-start failure drops the completion sender;
   the already registered actor converts that to one correlated Internal result.
6. Release the runtime lock and return to frame processing. Numeric/automatic
   candidates and conversion errors need no worker thread: place their cheap
   typed completion in the same one-shot, consumed through the same actor path.

The mailbox helper must preserve the returned Begin request on try_send failure
long enough to disarm its fatal-drop reply guard and cancel its start control.
Then release its permits and return Busy/Closed. Do not use the current send
helper if it discards that request before this disarm. Do not reserve a mailbox
slot across worker scheduling: a reserved-but-unsent request could otherwise
outlive close's synchronous drain.

### 3. Exact Private Types And One Completion Authority

Use these settings-specific types/names (private to ws or crate as required):

- `Message<Engine>::BeginWireSettings(BeginWireSettings<Engine>)` is the only new
  inbox variant. Keep native CheckSettings and ReplaceSettings unchanged.
- `BeginWireSettings<Engine>` contains a `SettingsReply`, a
  `oneshot::Receiver<PreparedSettingsResult<Engine>>`, a `PreparationControl`,
  and the shared `WireSettingsJobLease`. The lease also carries the startup
  semaphore's closed-state marker, not a strong runtime State reference.
  These are owned request state, not
  independently mutable authority copies.
- `SettingsReply` owns the command ID, session lease, exact room identity and
  weak Delivery destination. The command ID is correlation ONLY. Its consuming
  finish operation disarms an armed fatal-drop guard; dropping an armed reply
  closes only its matching old binding. This covers actor abort and queued
  registration destruction without accidentally closing a subsequent binding.
- `PreparedSettingsResult<Engine>` is
  `Result<PreparedSettings<Engine>, SettingsPreparationError>`.
  The closed error vocabulary is InvalidSettings, Busy and Internal; preserve
  typed underlying errors internally where needed, never arbitrary JSON values.
- `PreparationControl` distinguishes Immediate from Worker. Worker contains
  one bounded start gate and shared cancellation bit. Gate messages are the
  private enum Proceed/Cancel. Cancellation sets its bit BEFORE a nonblocking
  gate signal; a full Proceed gate is safe because the awakened worker checks
  that bit. Control destruction explicitly cancels/wakes: dropping one sender
  alone is insufficient while the runtime retains another sender. Cancellation
  cannot forcibly stop an already executing exact solver.
- `WireSettingsPending<Engine>` is Idle or InFlight with the ONE registered
  request. `wait(&mut self)` borrows the installed one-shot receiver, just as
  SettlementTracker::wait borrows its current receiver. Idle awaits pending.
- `WireSettingsCompletion<Engine>` contains the received typed result, including
  receiver-loss classification. It is constructed ONLY by that pending wait and
  consumed immediately by `complete_wire_settings`. There is deliberately NO
  freely enqueueable FinishSettings message, attempt map or callback bus.
  Receiver ownership proves which current request completed; neither command ID
  nor an externally supplied generation is used as completion authority.

Add the pending field to RoomActor and one branch to its existing select. Losing
the select to a snapshot, timer, settlement or inbox message does NOT take/drop
the pending receiver. Only final completion, explicit close rejection or actor
destruction consumes it. Do not alter the C3 storage receipt machinery.

On Begin dispatch, run the existing `check_settings(session)` first. It remains
the advisory current-admin/close/settlement/sole-seat/never-started check. Reject
without starting work if it fails, at self.revision. A second pending record is
rejected Busy rather than replacing the first (the service slot normally
prevents it). Otherwise install InFlight BEFORE sending Proceed to the worker.
No snapshot subscription is created by an update command.

On completion, take that one pending record, then check startup-stop state and
current actor authorization/eligibility again. Actor authorization is current
session -> current member -> current admin; normal check_settings then applies
close, pending settlement, sole member and permanent hand guards. Only after
those checks may a preparation error be reported or a candidate passed into
the unchanged `replace_settings`. Final actor authorization wins over a stale
conversion/solver failure. A stopped runtime takes the existing fail-closed
termination path, not a fabricated result from a dead actor.

Success emits exactly one Accepted at the Revision RETURNED by replace_settings,
after its atomic settings/grant replacement and existing publications. Failure
emits exactly one Rejected at this serialized actor operation's self.revision.
InvalidSettings maps to InvalidSettings; Busy to RateLimited; Internal to
Internal; actor errors retain codec::actor_error. No revision-zero fallback,
later snapshot query, premature enqueue ACK or uncorrelated preparation Error.

### 4. Close, Final Drain And Delivery Ordering

When a new Close intent is accepted, existing wire processing queues its Close
ACK first. Immediately after dispatch, the actor consumes/rejects an active
wire-settings pending record, without polling/waiting for its solver. Apply
current authorization first; a still-authorized request receives RoomUnavailable
at the current accepted-close revision. Disarm its reply, cancel the start gate,
drop its completion receiver, and retain worker ownership in the runtime.

Immediate finalization also calls this pending-rejection helper defensively as
part of the finalizer contract (it is normally already Idle), then closes and
drains the inbox. A queued BeginWireSettings is rejected/disarmed/cancelled there
at self.revision before any owner tombstone or RoomClosed is published. It never
starts preparation. This also covers direct private finalizer tests that do not
run the outer actor loop. No duplicate response is possible because taking the
pending record or draining the request consumes the only SettingsReply.

For the ordinary pre-first-hand close race, exact wire order on the same healthy
socket is Close Accepted(N+1), Settings Rejected(N+1), RoomClosed(N+1), with the
original settings command ID. The solver can still be barrier-held throughout
all three sends. For a deferred close after join/start overtakes preparation,
reject at the ACTUAL serialized close/rejection revision; a later settlement may
advance the eventual RoomClosed revision. Never predict that future revision or
delay an already possible rejection until solver/settlement completion.

Keep C2 terminal recipients unchanged: explicit subscribers plus close requester.
A separate non-subscribed settings requester receives its correlated rejection
before terminal publication but is not silently made a snapshot/terminal
subscriber. Its already-authorized queued rejection may drain through the
intentional tombstone using existing C2 behavior.

Add a narrow Delivery operation for settings results: under its pending mutex,
require open/valid session, exact active binding and live authority, then enqueue
the critical CommandResult. It returns without touching a new binding if the old
identity no longer matches; poisoned/invalid matching authority is fail-closed.
Its companion armed-reply cleanup closes only a matching binding. Do not use
bare Delivery::push from a service worker. Keep existing lock direction
Delivery.pending -> room.owner; actor owner locks are released before delivery.

All settings result publication is actor-owned and occurs before mark_closing.
Existing mark_closing/tombstone/member release/finish_close order is unchanged.
A late worker sends only into the retired one-shot; send failure drops the
candidate and solver lease. It has no delivery publication capability. Already
queued rejection -> terminal -> new-room frames keep FIFO; no second result,
old protected snapshot, or new-binding close can originate from late cleanup.

### 5. Concrete Preparation Owner, Worker Joining And Drop

RoomRuntime owns a bounded collection of custom settings worker records, separate
from actor JoinSet entries. There are no per-frame detached Tokio wrapper tasks.
Choose owned `std::thread::JoinHandle<()>` for these wire CPU workers, with a
bounded start gate and a Tokio one-shot result. This gives synchronous runtime
Drop a real join operation without requiring a blocked Tokio executor to make
progress. Normal wire operation remains nonblocking for actor and socket reader.

The native custom solver adapter remains async spawn_blocking. Extract ONLY its
existing worker-permit/cache-lease core into a crate-private typed `SolverWork`
guard in chip_service.rs: try_acquire the same static WORKER semaphore, and lease
from the same CACHE with the same cap/residency rules. Native with_custom_solver
retains that guard THROUGH its supplied operation, as today; its cancellation
and typed public APIs do not change. The wire CPU thread uses this same guard
after Proceed. It never starts a nested spawn_blocking job or independent cache.

Each custom wire thread first blocks only on its bounded native start gate.
After Proceed it checks cancellation/startup stop, tries SolverWork (Busy on
saturation), builds the immutable lease off-runtime, constructs the existing
cheap PreparedSettings<NlheGame> factory, and sends its typed result once.
Worker startup is bounded by the 128 job permits and one slot per room; only one
global custom solver is active. Numeric/automatic/error completions need no
thread. No thread is launched for a failed service admission.

The Arc job-lease owns BOTH the room slot and global admission permit. Pending
actor request and actual worker each retain it until their respective owned
work is finished; close may release the actor reference but not the worker's.
The worker's SolverWork separately retains the existing global CPU permit.
Worker records retain the join handle and cancellation/start sender, not an
extra job-lease reference after work has finished. Completed records are reaped
before another admission; only is_finished handles are joined in the ordinary
nonblocking service path. Record count is bounded even if completed handles
have not yet been reaped. Releasing permits at actual work completion does not
require keeping completed thread bookkeeping charged indefinitely.

Shutdown and Drop close startup admission FIRST, cancel/wake every registered
worker gate, close matching pending deliveries on fatal runtime termination,
and abort owned actors as today. Take the worker handles out under the runtime
lock, RELEASE that lock, then join EVERY native worker before releasing their
record storage. Join all workers even if one panicked; shutdown reports a typed
internal runtime failure only after cleanup. Drop does not panic. A currently
executing solver is finite CPU work and is allowed to finish; it cannot require
actor/network/DB/Tokio progress to exit. Cancellation prevents its candidate
from subsequently being applied. Never detach a handle or release a permit to
simulate cancellation of running CPU work.

This intentionally permits the STARTUP OWNER's shutdown/Drop to synchronously
wait for its bounded CPU workers after signalling them. It does not block normal
actor/read-loop execution or wait for a solver to send Close results. No new
background cleanup executor, global orphan registry, timeout-and-detach fallback,
or full-application shutdown framework is introduced. Tests that hold a worker
barrier while exercising owner Drop must drop the owner on a separate controlled
thread, so the test can release its own artificial barrier. Production has no
such indefinite barrier. Actor/auth/DB teardown order otherwise remains current.

### 6. Lifecycle And Cancellation Table

| Event | Mutation/reply | Required ownership result |
| --- | --- | --- |
| Before successful Begin enqueue | No admission, no mutation; existing typed codec Error | No worker launched; permits released |
| Begin queued, then immediate Close | Drain emits one correlated rejection before terminal | Gate cancelled; no solver start; thread joined/reaped |
| Advisory check fails | One actor-correlated rejection at current revision | Gate cancelled; no solver work; permits released after actual cleanup |
| Prepared success | Final actor recheck, atomic replace, one Accepted at returned revision | Candidate transferred to actor; old engine lease drops normally |
| Conversion/solver failure | Final actor reauthorization, then one correlated rejection | Candidate/resources released; no grant or revision mutation |
| Socket disconnect after admission, session still valid | Transport loss is NOT cancellation of an already enqueued logical command; final actor may still apply, but no reply can be delivered | Runtime retains work and permits through completion; no socket-owned task abort |
| Expiry/revocation before final authorization | Forbidden/no mutation; existing delivery validity can make reply unavailable | Worker still owned through finite cleanup; no renewed session authority |
| Close overtakes active preparation | One rejection before terminal, no solver wait | Receiver consumed; running worker retains permits; late candidate dropped |
| Runtime stop/Drop before final execution | Fail-closed, no later application or invented terminal result | Cancel gate, close matching delivery, abort actor, join actual CPU workers |
| Final synchronous actor execution wins before stop | Already applied edit is not rolled back by subsequent reply loss/termination | Same existing native accepted-operation semantics |
| Worker panic/start failure/sender loss | Actor maps live pending failure to one Internal result after reauthorization | Reap/join failure, release permits; do not strand pending record |
| Slow/poisoned delivery | Existing bounded queue fail-closed exception | No retry/spill/history and no effect on healthy recipients |

The disconnect rule follows the admission boundary: Begin is the whole logical
wire command already enqueued with owned authority, not a caller-owned native
pre-enqueue future. CommandResult::Accepted still means successful application,
not job admission. Native update_settings cancellation remains exactly as it was.
No public leave/disconnect seat policy or Task21 behavior is added.

### 7. Shared Input, Immutable Rules And Resource Scope

Extract the current room_mutations/input conversion into
`ws/settings_input.rs`, returning a private typed conversion error and checked
RoomSettings. HTTP create and wire UpdateSettings call the same conversion.
Numeric+visuals remains InvalidSettings; automatic, exact custom counts,
offered timers, numeric string amounts and all existing RoomSettings::parse
bounds remain unchanged. Preserve HTTP error status behavior. Public settings
DTOs, generated schemas and frontend validators are read-only dependencies.

The unchanged actor_settings::replace_settings owns sole-admin initial-grant
replacement and exact revision. Preserve name/seats/bounds, identity/code,
stable index, current role, chronology, auth SeatLease/fences, circulation,
automatic inventory/custom template, solver lease lifetime and coherent lobby
publication. No new transfer authority, password mutation, creation quota debit,
stats change, first-hand reset, next-hand policy or settings eligibility change.

## Exact Proposed Implementation Allowlist

This is the CLOSED proposed product path set for the subsequent single writer,
not permission for this consultation to edit product files. Paths marked new
must be created only when their owning implementation/proof unit is reachable.
No wildcard directory ownership is granted. If a genuinely necessary additional
path is discovered, report it before expanding the set; do not silently broaden.

| Path | Ownership/responsibility |
| --- | --- |
| backend/src/chip_service.rs | Shared SolverWork guard; retain native public API and cache/worker semantics |
| backend/src/api/room_mutations/input.rs | Consume shared conversion, preserve HTTP behavior |
| backend/src/ws/settings_input.rs (new) | Single DTO-to-checked-settings conversion |
| backend/src/ws/mod.rs | Register private settings modules |
| backend/src/ws/runtime.rs | Entry construction, service capability and local-worker ownership integration |
| backend/src/ws/runtime/ownership.rs | Typed Entry destination/room matching/room slot and worker record ownership |
| backend/src/ws/runtime/settings_lookup.rs (new) | Synchronous authenticated wire admission and exact lookup |
| backend/src/ws/runtime/settings_jobs.rs (new) | Bounded worker records, start/cancel/join/reap mechanics |
| backend/src/ws/runtime/settings_work.rs (new) | Typed NLHE candidate preparation using existing solver core |
| backend/src/ws/runtime/shutdown.rs (new) | Extract current runtime shutdown/Drop plus local settings joining; preserve actor settlement return behavior |
| backend/src/ws/handler.rs | Explicit production constructor and documented raw compatibility |
| backend/src/ws/codec.rs | UpdateSettings dispatch only; preserve existing command routing |
| backend/src/ws/connection.rs | Pass WsState to synchronous dispatch; no preparation await |
| backend/src/ws/wire_settings.rs (new) | Private begin/pending/completion/reply/lease/gate types |
| backend/src/ws/actor_wire_settings.rs (new) | Begin, final recheck/result and consuming close rejection |
| backend/src/ws/mailbox_wire_settings.rs (new) | Typed begin submission and unadmitted reply-guard disarm |
| backend/src/ws/commands.rs | One engine-typed BeginWireSettings variant |
| backend/src/ws/actor.rs | Pending field, borrowed select branch, close-after-ACK integration |
| backend/src/ws/actor_state.rs | Dispatch BeginWireSettings |
| backend/src/ws/actor_close.rs | Reject active pending before final drain/terminal |
| backend/src/ws/actor_drain.rs | Reject queued Begin registrations before terminal |
| backend/src/ws/delivery.rs | Exact-binding settings result and fatal-reply cleanup operations |
| backend/src/ws/actor_tests.rs | Register the new child test module only, reusing existing private generic fixture access |
| backend/src/ws/actor_wire_settings_tests.rs (new) | Private generic actor completion/close/authority tests |
| backend/src/ws/wire_settings_tests.rs (new) | Gate/reply ownership and binding-specific tests |
| backend/src/ws/runtime/settings_jobs_tests.rs (new) | Admission/worker permits/Drop/shutdown ownership tests |
| backend/src/ws/runtime/settings_wire_tests.rs (new) | Real authenticated socket barrier scenarios, using production dispatch |
| backend/src/ws/runtime/settings_wire_fixture.rs (new) | Private constructor-injected real HTTP/WS/auth/runtime fixture |
| backend/src/ws/runtime/settings_wire_races.rs (new) | Close/join/start/rebind barrier cases |
| backend/src/ws/runtime/settings_wire_lifetime.rs (new) | Disconnect/revocation/Drop/heartbeat and cleanup cases |
| backend/src/ws/runtime/settings_test_probe.rs (new) | cfg(test)-only typed preparation barrier/fault controls |
| backend/tests/support/http_server.rs | Production with_rooms composition only |
| backend/tests/room_settings_wire.rs (new) | Public real-socket settings test target |
| backend/tests/settings_wire/mod.rs (new) | Shared scenario dispatch for public target/consumer |
| backend/tests/settings_wire/fixture.rs (new) | Reuse existing HTTP/auth/socket fixtures and owned cleanup |
| backend/tests/settings_wire/modes.rs (new) | Numeric/automatic/custom exact visible outcomes |
| backend/tests/settings_wire/rejections.rs (new) | Input/auth/frozen-policy/revision outcomes |
| backend/examples/room_settings_wire_consumer.rs (new) | Standalone public HTTP+WS consumer with cleanup receipts |
| backend/examples/room_http_consumer.rs | Production with_rooms composition |
| backend/examples/room_settings_service_consumer.rs | Production composition; retain native mutation assertions, correct obsolete wire-disabled summary |
| backend/src/protocol/README.md | Document production constructor, final result/admission/close/disconnect semantics; no DTO changes |

New private test modules are declared in their owning new source modules or
runtime.rs, except actor_wire_settings_tests is a child of actor_tests.rs so it
can reuse that fixture's private actor/handle fields without widening production
visibility or copying the actor. Only that module declaration changes actor_tests.
Keep each file <=250 attribute-inclusive pure LOC, functions <=100 lines and
arguments <=3 using named domain values. Existing native public signatures stay
compatible; no new blanket lint allowances. Split a listed new responsibility
before its first implementation if the limit cannot fit, and have the parent
approve the exact additional path rather than inventing a SIZE_OK exemption.

### Named Read-Only Inputs And Compile Dependencies

- Native behavior: runtime/settings.rs, mailbox_settings.rs, prepared_settings.rs,
  actor_settings.rs, settings.rs, nlhe.rs and all existing native settings tests.
- Wire schema/projection: protocol/dto.rs, dto/settings.rs, events.rs, errors.rs,
  ws/transport.rs, actor_transport.rs, nlhe_transport.rs, outbound.rs and
  delivery_binding.rs. No schema/DTO/projection policy edit is needed.
- Authority/closure: registry.rs, ownership.rs, admin.rs, actor_members.rs,
  actor_settlement.rs, settlement_port.rs, auth SessionLease/SeatLease and C2/C3
  fixtures. Do not edit receipt policy, seat lifecycle or transfer behavior.
- Public fixture roots/helpers: tests/support/{database,room_fixture,close_wire,
  departure_fixture}.rs and examples/support/socket_transport.rs. Read actual
  transitive module aliases before importing; the new root must explicitly
  declare the helpers its imported modules require. Preserve current consumers.
- Engine solver/cache/config and native with_custom_solver worker tests are
  read-only algorithm/resource contracts. No engine, DB, Cargo/lock/config,
  frontend, generated artifact, persistence or main executable edits.

## Ordered Implementation Units And Ownership

One writer implements this cohesive feature, tests it, and hands the complete
candidate to the parent. Do not run competing runtime/transport writers or land
half-feature commits. The order below is dependency order within that candidate,
not authorization to publish unreachable production hooks as separate features.

1. Read native/input/close tests; add meaningful red wire and private close cases
   using the existing production surface. Freeze the root/helper module graph.
2. Extract shared input and the typed solver worker core with native behavior
   tests. These have existing live callers and are independently verifiable.
3. Implement private Begin/pending/completion/reply ownership together with
   actor dispatch/select/drain/close and targeted direct tests. Compile-coupled
   files are commands, actor, actor_state, actor_close, actor_drain, delivery,
   the three new wire modules and ws/mod.rs. No generic transport rewrite.
4. Implement Entry lookup, bounded native worker handles/gates/permits and
   shutdown/Drop as one local runtime unit. Compile inputs are SolverWork and
   the typed Begin protocol; add runtime ownership and real-socket barrier tests.
5. Wire production WsState, codec/read-loop input, HTTP helper and both production
   examples together. This closes the actual HTTP-created-room-to-wire feature;
   retain raw/fake constructor compatibility and native consumers.
6. Complete public modes/rejection suite, standalone consumer, documentation,
   full regression/strict/build checks and exact path/size review. Parent then
   performs its own QA and ONE independent gate before any atomic landing plan.

No code/test/build is executed by this contract continuation. The implementation
writer must run the repo's current gates with MAIN's existing target and record
actual counts/exits. Known LSP timeouts remain UNVERIFIED; no retry/install or
clean-LSP claim is authorized by this note. Task20d1 and C3 remain closed scope.

## Final Fulfillment Matrix

Every row is an implementation acceptance obligation, not a result claimed here.

| ID | Scenario and required observable proof | Primary proof owner |
| --- | --- | --- |
| W1 | HTTP-created room, no typed actor passed to WS: sole admin numeric/automatic/custom updates each get one Accepted at the applied revision; no premature ACK | public modes + consumer |
| W2 | Exact stack/inventory/counts/fixed custom bounds, identity/code/index/admin/chronology/fence retained; HTTP lobby and recipient room projection agree | modes + native regressions |
| W3 | Invalid JSON/unknown fields/numeric amounts keep InvalidMessage; valid envelopes with invalid bounds/template/Numeric+visuals get correlated InvalidSettings with unchanged revision | rejections |
| W4 | Non-admin, foreign room/incarnation/registry, expiry/revocation and loss of admin before final completion never mutate; final authorization precedes prepared failure | private actor + public rejection/lifetime |
| W5 | Second seat and permanent first-hand marker reject even if later sole/Waiting; no other-player stack reset or reopened eligibility | existing native guard + new actor/wire cases |
| W6 | Second same-room request fails Busy while first is held; global 128 permits and single native custom-worker/residency saturation remain bounded and fail-fast | jobs + real socket races |
| W7 | Barrier-held custom prep, then join/start: join/start finish without releasing solver; final settings rejection preserves those current grants/turn/revision | races |
| W8 | Barrier-held prep, Close on same healthy socket: observe Close ACK, original settings-ID Rejected, RoomClosed in that order at exact immediate-close revision WHILE worker release signal has not fired | real socket races |
| W9 | Close wins before Begin is dispatched: queued registration drain gives exactly one rejection before terminal, never grants Proceed, drops provisional candidate/lease | private actor + runtime gate |
| W10 | After W8, create/join/subscribe a new room on same socket before releasing old worker; late old candidate causes no mutation, second result, old state or new-binding close; old FIFO stays intact | real socket races |
| W11 | Non-subscribed settings requester gets its correlated rejection without implicit snapshots; subscribed/close-requester terminal delivery remains C2 | private delivery + real socket |
| W12 | During held prep, actual RequestSnapshot and other read/control frames are serviced; heartbeat Ping/Pong remains usable and writer/input budgets unchanged | real socket lifetime |
| W13 | Disconnect after Begin does not cancel logical command if session stays valid; reconnect sees final authoritative outcome. Revocation/expiry before final execution instead prevents mutation and protected delivery | lifetime |
| W14 | Runtime shutdown/Drop before gate, during solver, after candidate send and before actor completion: stopped service cannot apply late candidate; gates wake, every actual thread joins, no state pin or early permit release | jobs + lifetime |
| W15 | Close rejection does not release room/global job permits while barrier-held worker still owns work; release/finish permits and candidate solver lease are eventually reclaimed; global worker bound still holds | jobs + races |
| W16 | Worker start fault, typed solver failure/panic, receiver loss and final actor error produce one current-revision correlated rejection while live, or established fail-closed termination, never fabricated revision | injected private cases |
| W17 | Borrowed select receiver survives unrelated inbox/timer/settlement selections; consumed completion cannot be replayed using a command ID; no duplicate reply after close | private generic actor |
| W18 | Existing native settings cancellation/accepted-reply-loss, raw/fake actors, Pause/Resume/Close/C3 receipts and all current public consumers remain valid | full regression + actual consumers |

Use constructor-only `cfg(test)` typed probes in the local preparation boundary:
entered, release and finished signals, plus explicit typed start/prepare faults.
They must run the SAME service admission, actor Begin, actual worker/solver core,
final receiver and socket dispatch as production. A held-worker Busy test alone
does not prove W8: W8 needs THIS command admitted and registered, with its own
preparation still held. Include both registered-active and queued-registration
barriers. Test barriers must release/join in all failure/panic cleanup paths.

Private lib tests can compose real HTTP/WS using a private injected runtime
constructor; external tests/consumer use the ordinary public constructor. Do not
add public seed/debug/fault endpoints, features or production callback hooks.
Use event synchronization, not sleeps; keep ports/db/temp roots run-unique.
Socket fixtures retain cleanup ownership through failed assertions: sockets,
server, room workers/actors, then auth/database. Do not move a JoinHandle into a
timeout and detach it on timeout. The standalone consumer must emit actual
scenario and cleanup-complete receipts; it is not a DB durability claim.

## Continuation Verification And Final Verdict

READY: the user's chosen close rejection guarantee now has an actor-visible
admission boundary, a single owned typed completion, exact revision/FIFO rules,
explicit late-result disposal, production lookup/wiring, and a concrete bounded
worker/permit/join lifecycle. No further aim/general-strategy question remains
for this contract. The synchronous startup-owner CPU join is an explicit local
ownership choice, not an undocumented detached cleanup path or a claim that
arbitrary CPU work can be asynchronously cancelled.

Verification in this continuation: re-read the existing 252-line historical
artifact and current plan decision; re-read runtime creation/shutdown/ownership,
native settings, actor run/select, borrowed settlement receiver pattern,
close/drain, Delivery, WsState and shared HTTP composition. Re-read relevant
consumer source and searched current UpdateSettings/native API call sites.
Then read back the full appended contract to audit ownership and race coverage;
corrected the finished-handle join lock boundary, explicit cancellation wakeup,
and generic private-test fixture module dependency before declaring READY.

All earlier source findings remain the observed baseline, not newly executed
tests. Actual product implementation, red/green proof, full strict/build/test
gates, real consumer runs, parent QA, independent approval and atomic landing
are FUTURE work. Known LSP timeouts remain UNVERIFIED. Only this one contract
artifact was changed; no code/test/config/lock/plan/index/other-notepad writes,
Cargo/npm/build/test/Git operations, worker dispatch or installs occurred.

Final local clock observation for the contract audit: 2026-10-28T18:25:58Z,
within the continuation's 18:30:13Z limit and parent's fixed checkpoint window.
The opening READY status refers ONLY to this appended resolved contract and
does not rewrite the original BLOCKED result or missing Oracle consultation.
