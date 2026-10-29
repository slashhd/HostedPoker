# Task 20d2 Independent Final Gate Run 3

- Status: IN PROGRESS
- Reviewer: Oracle leaf gate
- Opened UTC: 2026-10-29T08:37:06Z
- Deadline UTC: 2026-10-29T12:25:27Z
- Workspace: C:\Users\leovo\Desktop\Programmieren\HostedPoker
- Required HEAD: 58c7fe1ca2904afd0d8398b498f1153ea040c056


## Phase 1 - Contract and preflight (2026-10-29T08:38:29Z)

- Required HEAD observed exactly: 58c7fe1ca2904afd0d8398b498f1153ea040c056 on master.
- Index diff is empty. Product working tree contains exactly the expected 19 modified tracked backend paths plus 22 untracked backend paths; plan/.omo runtime metadata remains foreign and is not normalized.
- Normative decision confirmed verbatim in task20d2-contract.md:258-274: 'Yes, give a rejection, we don't just want the user to go quietly into the dark.'
- Contract read: task20d2-contract.md:278-749; implementation matrix read: task20d2-implementation-run2.md:183-295; latest verified CSV, parent QA, current plan Task20d2, learnings/issues, and Task20d1 delivery read.
- LSP status remains UNVERIFIED: all 40 Rust attempts previously timed out. No retry or install will be performed.

## Phase 2 - Frozen candidate and preservation baseline (2026-10-29T08:39:10Z)

- Candidate hash match: True (41/41 checked; mismatches 0).
- Candidate attribute-inclusive pure LOC match: True (40 Rust + README; mismatches 0); every listed source remains <=250.
- Product status inventory: tracked modified=19, untracked new=22, union=41, unexpected=0, missing=0.
- Frozen nonowned tracked product/config paths checked: 379; mismatches=0.
- Control hashes: .cargo/config.toml=18CAA08F632696861C59E483FB4287A419FBB5169FDA12B9998B7D92DE1311CF; .git/index=CD9AB738778987A0A2DB3C61E1E92BF5FD2107ABB85201B304E68EB86CE593A8; .git/HEAD=F6F2B945F6C411B02BA3DA9C7ACE88DCF71B6AF65BA2E0D89AA82900042B5A10; .git/config=05BECDB83BB897F6103C8D91439E2E9092144EDF5B3955A746FCE4975C12BFDC.

## Phase 3 - Fresh full backend tests (2026-10-29T08:41:00Z)

Command: rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --all-features
- Full backend test exit=0; END=2026-10-29T08:44:26Z; raw output: task20d2-gate-run3-backend.log.
- Parsed raw full-test block: result suites=1, passed=0 (including docs), failed=0, ignored=0, filtered=0; START 2026-10-29T08:41:00Z rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --all-features; 
- Correction: parsing the mixed native-output encoding after removing NUL separators yields 65 result suites, 519 passing = 511 non-doc + 8 docs, 0 failed, 0 ignored, 0 filtered; START 2026-10-29T08:41:00Z, END 2026-10-29T08:44:26Z, exit 0. The preceding one-suite parse was an evidence-decoding artifact, not a test result.

## Phase 4 - Fresh repeat of all library and public wire tests (2026-10-29T08:45:45Z)

Command: rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --lib --test room_settings_wire
- Focused repeat exit=0; expected 127 library + 10 public wire cases; END=2026-10-29T08:46:06Z; raw output: task20d2-gate-run3-focused.log.
- Parsed focused results (passed/failed/ignored/filtered): 127/0/0/0, 10/0/0/0; result suites=2. Includes all 20 real runtime/socket and 14 direct actor/ownership cases within lib127, plus public wire10.

## Phase 5 - Fresh standalone consumers (2026-10-29T08:46:37Z)

### New room settings wire consumer (10 scenarios)
- room_settings_wire_consumer exit=0; END=2026-10-29T08:46:43Z; expected 10 cleanup-gated scenario receipts; raw output: task20d2-gate-run3-consumers.log.
- room_http_consumer exit=0; END=2026-10-29T08:46:57Z; real TCP create/join/lobby cleanup receipt recorded.
- room_settings_service_consumer exit=0; END=2026-10-29T08:47:09Z; native settings compatibility and production with_rooms composition cleanup receipt recorded.
- room_admin_wire_consumer exit=0; END=2026-10-29T08:47:22Z; existing authenticated Pause/Resume wire9 compatibility receipt recorded.
- room_settings_actor_consumer exit=0; END=2026-10-29T08:47:33Z; raw/generic actor and native replacement compatibility cleanup receipt recorded.
- room_settlement_failure_native_consumer exit=0; END=2026-10-29T08:47:46Z; native C3 receipt compatibility and cleanup recorded.
- room_settlement_failure_consumer exit=0; END=2026-10-29T08:47:57Z; wire C3 receipt compatibility and cleanup recorded.
- room_close_consumer exit=0; END=2026-10-29T08:48:09Z; Close5 FIFO/terminal compatibility and cleanup receipts recorded.

## Phase 6 - Rust strict/static/build gates (2026-10-29T08:48:21Z)

Command: rtk proxy cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets --all-features -- -D warnings
- Strict all-target/all-feature Clippy -D warnings exit=0; END=2026-10-29T08:48:24Z.
- Whole Rust fmt --check exit=0; END=2026-10-29T08:48:35Z.
- Locked all-target/all-feature build exit=0; END=2026-10-29T08:48:44Z.

## Phase 7 - Frontend regression gates (2026-10-29T08:49:00Z)

Command: rtk proxy npm.cmd --prefix frontend run test
- Frontend Vitest (including Rust parity consumers) exit=0; END=2026-10-29T08:49:14Z.
- Frontend lint exit=0; END=2026-10-29T08:49:27Z.
- Frontend and e2e TypeScript typecheck exit=0; END=2026-10-29T08:49:40Z.
- Frontend production build exit=0; END=2026-10-29T08:49:52Z.
- Consumer raw-log audit: starts=8, ends=8, nonzero exits=0; new settings receipts=10/10, Pause/Resume receipts=9/9, native C3=5/5, wire C3=3/3; HTTP/settings-service/raw-actor/Close receipts present and all commands exited 0.
- Static/build raw-log audit: clippy=0, fmt=0, build=0, frontend-test=0, frontend-lint=0, frontend-typecheck=0, frontend-build=0; frontend test files=10, tests=239, failures=0. Frontend test output shows actual Rust export/parity and lobby-wire consumer execution.

## Phase 8 - Independent source and contract audit (2026-10-29T08:53:12Z)

### Authority, admission, completion, close, and ownership

- Production composition is explicit: WsState::with_rooms derives auth and registry from the same RoomService (backend/src/ws/handler.rs:41-52); the raw WsState::new path retains explicit ILLEGAL_ACTION for update_settings (backend/src/ws/codec.rs:101-120). RoomService::update_settings(actor, member, settings) and native check/replace/cancellation remain unchanged (backend/src/ws/runtime/settings.rs:12-74; backend/src/ws/mailbox_settings.rs:10-39).
- Admission is synchronously bounded by the exact runtime Entry, per-room one-slot semaphore, shared registry.jobs(128), and settings_jobs length(128). Successful ActorHandle::begin_wire_settings try_send is the admission point; failed try_send recovers the exact request, disarms its reply guard, and drops/cancels its gate and permits (backend/src/ws/runtime/settings_lookup.rs:31-137; backend/src/ws/mailbox_wire_settings.rs:9-27). No reserved mailbox slot, unbounded queue, or Tokio wrapper task exists.
- Exact member/incarnation and Arc identity are enforced by registry.member plus Entry::matches (backend/src/ws/registry.rs:55-91; backend/src/ws/runtime/ownership.rs:62-66). Client input contains room identity/settings only; no actor handle or completion generation crosses the boundary.
- The actor owns the sole borrowed one-shot completion. WireSettingsPending::wait borrows the installed receiver; WireSettingsCompletion is privately constructible and command ID is correlation only (backend/src/ws/wire_settings.rs:203-240; backend/src/ws/actor.rs:187-220). check_settings runs before Proceed and again before error/candidate handling; replace_settings supplies the applied revision (backend/src/ws/actor_wire_settings.rs:11-61; backend/src/ws/actor_settings.rs:20-132).
- Close ordering is actor serialized: wire Close enqueues its ACK, the run loop rejects an active registration, finalization drains queued Begin requests, then mark_closing/IntentionalClosed/RoomClosed execute (backend/src/ws/actor_transport.rs:104-151; backend/src/ws/actor.rs:187-220; backend/src/ws/actor_close.rs:41-83; backend/src/ws/actor_drain.rs:13-53). Deferred rejection uses current self.revision, not a future terminal revision.
- SettingsReply disarms exactly once; settings_result requires the exact active binding and live authority. Fatal drop cleanup closes only a matching identity, so a retired old worker cannot enqueue, mutate, or close a new binding (backend/src/ws/wire_settings.rs:16-63; backend/src/ws/delivery.rs:81-116). Update requests never enter subscribers.
- WireSettingsJobLease owns a private typed pair of OwnedSemaphorePermit values behind one private empty trait with one private implementation and a constructor requiring the pair (backend/src/ws/wire_settings.rs:169-200). This is real RAII, exports no callback/release authority, and has no alternative implementation. Actor request and worker hold Arc references; SettingsJob holds only Weak, so room/global permits cannot release until both owned paths finish.
- Custom work uses bounded std::thread JoinHandle records and the existing SolverWork/WORKER/CACHE core. Workers have no State Arc. Finished handles are removed under the runtime lock and joined after it; shutdown/Drop close admission, cancel gates, abort actors, take records, release the lock, and join every handle even when one panics (backend/src/ws/runtime/settings_work.rs:13-78; backend/src/ws/runtime/settings_jobs.rs:11-71; backend/src/ws/runtime/shutdown.rs:4-86). Normal actor/reader/Close paths never wait for executing CPU work.
- Input conversion is shared by HTTP and wire without changing numeric/automatic/custom/timer/bounds behavior (backend/src/ws/settings_input.rs:1-49; backend/src/api/room_mutations/input.rs:23-44). No DTO/schema/generated/frontend/engine/DB/main/manifest/lock change exists.

### W1-W18 fulfillment audit

- W1 PASS: public room_settings_wire modes and new standalone consumer use HTTP-created rooms and production with_rooms; Numeric/Automatic/Custom each receive one Accepted at revision 1 with no client actor.
- W2 PASS: modes.rs:73-106 asserts identity/index/admin, 4000/2400 stacks, exact automatic/custom inventory, fixed custom bounds, stable room code, lobby/settings coherence; full native chronology/grant/fence regressions passed.
- W3 PASS: rejections.rs:86-153 and consumer verify invalid bounds/template/Numeric+visuals as correlated unchanged-revision InvalidSettings and malformed/unknown/numeric-amount envelopes as InvalidMessage.
- W4 PASS: public nonadmin/foreign cases, actor current-admin-precedence test, expiry/revocation runtime cases, exact Entry Arc match, and fresh full auth regressions prevent unauthorized mutation or protected delivery.
- W5 PASS: public second-seat rejection and actor first-hand-marker precedence preserve settings/grants even after the candidate/error is prepared; existing sole-seat/permanent-hand policy passed.
- W6 PASS: busy_reads proves same-room RateLimited while reads remain live; global_budget and capacity prove fail-fast global128 and exactly128 owned worker records with request129 rejected and permits reclaimed.
- W7 PASS: settings_wire_races::join admits another seat and starts the hand before held solver release; final rejection at revision2 preserves seats, grants, turn, and settings.
- W8 PASS: held_solver_close_rejects_before_terminal... observes Close21 Accepted(1), Settings20 Rejected RoomUnavailable(1), RoomClosed(1) while probe.released=false and room/global permits remain held.
- W9 PASS: queued_production_registration... queues Close before Begin, then proves ACK/rejection/terminal FIFO, started=false, no Proceed, receiver/lease reclamation.
- W10 PASS: close_rebind creates and subscribes a new room on the same socket before releasing old work; later snapshot remains new identity/revision0 with no second old result or binding close.
- W11 PASS: separate_requester uses distinct healthy sockets; the non-subscribed settings requester receives only its correlated rejection and remains absent from RoomClosed recipients.
- W12 PASS: busy_reads services RequestSnapshot+ACK and Ping/Pong while custom work is held; fresh full ws_idle/ws_security/backpressure suites preserve heartbeat and input/queue budgets.
- W13 PASS: disconnect retains admitted logical work and reconnect observes authoritative revision1; revocation and direct expiry prevent mutation and protected delivery.
- W14 PASS: six controlled Drop/shutdown phases cover before gate, during solver, and after candidate send for both owner paths. Stop closes admission, blocks only the controlled owner thread, joins every worker outside locks, prevents mutation, and releases State/permits after actual finish.
- W15 PASS: close_rebind checks global permits=127 and old room slot=0 after rejection/terminal while work remains held, then 128 after finish; every runtime case asserts final global128.
- W16 PASS: start fault, typed preparation failure, panic, sender loss, receiver loss and final factory failure produce one current-revision correlated rejection or typed fail-closed runtime failure; panic join still performs cleanup.
- W17 PASS: direct borrowed_receiver and unrelated_settlement tests drop losing select futures yet consume the same receiver once; completion provenance is private and Close paths cannot replay.
- W18 PASS: fresh 519-case backend run, 239 frontend tests/static/build, native settings consumer, raw actor consumer, Pause/Resume9, native C3 five, wire C3 three, and Close consumer all pass. Public native API and C3 receipt machinery remain compatible.

### Manual QA and adversarial evidence matrix

| # | Scenario | Fresh command/evidence | Expected and observed | Verdict |
|---|---|---|---|---|
| 1 | HTTP-created numeric/automatic/custom settings | room_settings_wire_consumer in task20d2-gate-run3-consumers.log | 3 accepted applied revisions, exact settings/grants/lobby, cleanup receipts | PASS |
| 2 | Required Close overtakes held custom solver | lib127 focused test held_solver_close... | Close ACK -> correlated Settings rejection -> RoomClosed at revision1 while release=false | PASS |
| 3 | Same-socket new binding before old worker finishes | same close_rebind real-socket test | New room snapshot/ACK remain revision0; no old mutation/result/close | PASS |
| 4 | Malformed/unknown/numeric JSON and invalid settings | public wire10 + consumer Malformed/Invalid* | InvalidMessage or correlated InvalidSettings; original room unchanged | PASS |
| 5 | Same-room and global saturation | busy_reads/global_budget/capacity in lib127 | Fail-fast RateLimited; 128 bound; request129 does not grow records | PASS |
| 6 | Close before queued Begin dispatch | queued real runtime + direct actor cases | Exactly one rejection before terminal; worker started=false/no Proceed | PASS |
| 7 | Disconnect, expiry, revocation | disconnect/revoked/expired lib cases | Admitted disconnect may apply; invalid authority cannot mutate/deliver | PASS |
| 8 | Drop/shutdown/fault/panic/sender loss | six stop phases + four fault cases | Owner joins finite workers, no detach/late apply, permits return128 | PASS |
| 9 | Adjacent native/raw/Pause/C3/Close compatibility | seven existing consumer commands | All exits0 with cleanup receipts (Pause9, nativeC3 five, wireC3 three, Close) | PASS |
| 10 | Full regression/static/build | backend519, frontend239, Clippy/fmt/build/lint/typecheck/build | No failed/ignored/filtered backend case; all strict gates exit0 | PASS |

### Failure-mode and evidence-integrity checks

- Malformed/stale: public malformed inputs, foreign incarnation, stale delivery identity, and late old candidate all have explicit current probes and pass.
- Cancellation/interruption: full-mailbox unadmitted disarm, disconnect, revocation, owner Drop/shutdown, worker start failure/panic/sender loss, and native cancellation regressions all ran. Timeouts are test bounds only; no claim of proving arbitrary host CPU termination is made.
- Dirty/unexpected paths: preflight compared exact 41 status paths and hashes plus 379 frozen nonowned paths; final repetition follows below. Foreign .omo/plan/runtime metadata is preserved, not restored or normalized.
- Flaky/misleading evidence: full suite and a second fresh lib127+wire10 run both pass with zero filtered/ignored; raw START/END blocks and command exits were parsed rather than trusting prior prose. The earlier incorrect one-suite parse is explicitly corrected above.
- Hung/cleanup: real fixtures use bounded event synchronization, not sleeps; every fresh consumer reports owned socket/server/room/auth/database cleanup. The runtime tests release artificial barriers and join controlled stop threads.

### Security, scope, and code-quality audit

- Final authority is live session -> exact member -> current admin -> unchanged settings eligibility. Delivery requires exact binding and live authority. Unknown fields and numeric money are rejected; errors are typed and do not echo secrets. No client-controlled actor, callback, revision authority, raw JSON completion, unsafe, cast, new logger, or secret-bearing output was introduced.
- All 40 Rust candidate files match the verified attribute-inclusive pure-LOC inventory and remain <=250 (maximum239). New/modified code contains no TODO/FIXME/HACK, unsafe, blanket allow, new lint suppression, dummy use, or production logger. New signatures use at most three parameters; the sole existing public native too-many-arguments expectation is unchanged.
- Source modules remain cohesive: checked input, actor-owned completion, runtime lookup, worker ownership, preparation, shutdown, and proof fixtures are separate narrow responsibilities rather than a generic framework.
- Honest limits: this gate does not claim DB durability, full-platform completion, Task21/22, arbitrary CPU cancellation, or clean LSP. Rust LSP remains UNVERIFIED by explicit instruction.

## Phase 9 - Final preservation and cleanup (2026-10-29T08:54:06Z)

- Final candidate: hashes 41/41 match; LOC mismatches=0; tracked modified=19, new=22, unexpected=0, missing=0.
- Final frozen nonowned product/config/lock paths: 379 checked, mismatches=0; unexpected frontend/e2e/.cargo untracked=0.
- Final Git controls: branch=master; HEAD=58c7fe1ca2904afd0d8398b498f1153ea040c056; index empty=True; control-hash mismatches=0; operation markers=0.
- Cleanup: relevant Cargo/Rust/product consumer processes=0; fixture cleanup receipts all present; ignored compiler/frontend build artifacts are not product source drift.
- Cargo RELEASED UTC: 2026-10-29T08:54:06Z.

## Own command ledger

- Read-only Git/inventory: rtk git --no-optional-locks status/diff/rev-parse/branch/ls-files, with GIT_MASTER=1; no staging or history operation.
- Backend full: rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --all-features.
- Independent repeat: rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --lib --test room_settings_wire.
- Consumers: rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example for room_settings_wire_consumer, room_http_consumer, room_settings_service_consumer, room_admin_wire_consumer, room_settings_actor_consumer, room_settlement_failure_native_consumer, room_settlement_failure_consumer, room_close_consumer.
- Rust gates: rtk proxy cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets --all-features -- -D warnings; cargo fmt --all --manifest-path backend/Cargo.toml -- --check; cargo build --locked --manifest-path backend/Cargo.toml --all-targets --all-features.
- Frontend gates, serialized after Rust Cargo commands: rtk proxy npm.cmd --prefix frontend run test; lint; typecheck; build. The test command itself exercised the repository Rust parity consumers.
- PowerShell read-only SHA256/LOC/frozen-inventory/control/process/marker audits before tests and at final release. No LSP retry/install, dependency install, source/config/lock/index edit, stage, commit, reset, stash, push, or worktree action.

## Evidence audit

- Current source was independently read in all 41 candidate paths (including all 22 untracked files), the 19 tracked patches, and neighboring native settings, solver, registry/authority, actor close/drain/transport, delivery binding, settlement, and ownership code.
- Current tests were read at source, including real production constructor flows and constructor-only cfg(test) typed probes. Latest historical raw START/END blocks were checked but were not counted as this gate command evidence.
- Fresh raw artifacts: task20d2-gate-run3-backend.log, -focused.log, -consumers.log, -clippy.log, -fmt.log, -build.log, and four -frontend-*.log files. All command exits are 0; the artifact decoding correction is recorded rather than hidden.
- Success criteria W1-W18 each have current source plus fresh execution evidence above. No QA matrix row failed and no required criterion remains unproven.

## Final verdict

- VERDICT: APPROVE
- CONFIDENCE: HIGH
- Blocking issues: none.
- Rationale: the exact frozen 41-path candidate implements the user-selected correlated rejection before RoomClosed without waiting for solver work, prevents late candidate effects, preserves native/raw/C3 behavior, and satisfies the bounded ownership/authority/FIFO contract under fresh full, focused, consumer, strict, frontend, preservation, and cleanup verification.
- Finalized UTC: 2026-10-29T08:54:30Z (within the run3 deadline 2026-10-29T12:25:27Z).
- Status: COMPLETE. Approval applies only to this exact 41-path byte set at HEAD 58c7fe1ca2904afd0d8398b498f1153ea040c056; any product-byte change requires a fresh gate.
