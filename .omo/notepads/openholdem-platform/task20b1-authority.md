# Task20b1: Settings Authority And Observation Prerequisite

2026-10-23, MAIN only, starting HEAD `f4a3524`. Implementation evidence, not approval. No commit or staging. Existing untracked operational metadata preserved.

## Delivered Boundary

Implemented only Ownership And Observation steps 1-6 in `task20b-design.md`, following plan C-2/C-4/C-7/C-8 and Task20. Settings replacement remains unavailable.

- `RoomOwner { settings, state: OwnerState }` retains checked lobby configuration before attachment and immutable derived publication afterward, under the existing owner mutex. No new lock.
- Attachment constructs the engine from that guarded settings value, initializes `RoomActor.settings`, and transfers only lifecycle state. Factory signatures, `RoomGame`, `NlheGame`, custom solver algorithms and production preparation are unchanged.
- Actor admission, deadlines and wire facts read actor settings, never publication. Ordinary publication replaces settings, seats and circulating total under one owner guard. Notification and projection happen after its release.
- `RoomHandle::settings()` authorizes the live session and returns an owned settings clone under the existing mutex, with typed poison failure. Existing expression callers compile unchanged; no shim.
- Drop and runtime retirement replace only `owner.state`, preserving the final settings publication.
- Public summaries carry owned `PublicRoomObservation { occupied, phase, settings }` from one actor dispatch. Lobby/stopped observations copy equivalent facts under one guard, then release it before encoding. Encoding reads only observation settings and immutable room identity/code/password-lock metadata, never newer configuration after an await.
- Existing test assertions were not changed. One new cheap encoder regression uses an old paused observation and deliberately different newer publication (name, capacity and timer), proving the returned summary retains the complete old observation. It introduces no production mutation path.

## Exact Changed Paths

| Path | Responsibility | Measured code lines |
| --- | --- | ---: |
| `backend/src/ws/ownership.rs` | Owner wrapper/state and guarded lobby admission | 128 |
| `backend/src/ws/handle.rs` | Owned authorized settings snapshot; remove `Room.settings` | 103 |
| `backend/src/ws/creation.rs` | Initialize lobby settings authority | 129 |
| `backend/src/ws/actor.rs` | Attach actor settings and state-only Drop | 203 |
| `backend/src/ws/actor_members.rs` | Actor admission and atomic derived publication | 105 |
| `backend/src/ws/actor_state.rs` | Coherent summary dispatch and actor timeout configuration | 227 |
| `backend/src/ws/actor_transport.rs` | Wrapper lookup and actor-owned wire settings | 142 |
| `backend/src/ws/codec.rs` | Mechanical `OwnerState` transport lookup only | 125 |
| `backend/src/ws/runtime/ownership.rs` | State-only retirement | 64 |
| `backend/src/ws/lobby.rs` | Owned observation and pure summary encoder | 115 |
| `backend/src/ws/lobby/tests.rs` | Held-observation coherency regression, new file | 49 |
| `.omo/notepads/openholdem-platform/task20b1-authority.md` | This evidence | n/a |

Counts exclude blank/comment/hash-prefixed lines. Every changed Rust file is below 250 even by total physical lines. Actor and actor-state are in the warning band; future settings-replacement responsibility belongs in the design's separate `actor_settings.rs`, not added to either file.

## Baseline And Final Gates

All terminal commands used `rtk proxy`, existing lean profiles and the same `backend/target`. No dependency, manifest, config, RUSTFLAGS, worktree, protocol DTO, generated-contract or frontend changes.

| Gate | Command / result |
| --- | --- |
| Unchanged baseline before edits | `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test room_admin --test room_actor --test runtime_rooms --test room_admission --test lobby_api`: exit 0, 49 passed = admin 9 + actor 12 + runtime 3 + admission 8 + lobby API 17; zero failures/ignored/filtered |
| Focused final migration gate | Same command: exit 0, same 49 passed, unchanged assertions |
| New regression | `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --lib ws::lobby::tests::held_observation_encodes_original_settings_when_publication_has_advanced -- --exact --nocapture`: exit 0, 1 passed, 53 filtered |
| Full backend | `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml`: exit 0, 384 passed = 54 library + 323 integration + 7 doctests, zero failures/ignored/filtered in the full run |
| Format | `rtk proxy cargo fmt --manifest-path backend/Cargo.toml --all -- --check`: exit 0 |
| Clippy | `rtk proxy cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets -- -D warnings`: exit 0, no warnings |
| Build | `rtk proxy cargo build --locked --manifest-path backend/Cargo.toml`: exit 0 |
| Diff whitespace | Read-only diff check via the requested executable-token-safe wrapper: exit 0 |

The initial fmt check correctly reported two formatting differences in `ownership.rs`; both were applied with `apply_patch`, and subsequent checks passed. The first full-suite command exceeded the terminal's 120000 ms whole-command budget after compilation and during lobby-live execution; that interrupted run is NOT counted as passing. The unchanged rerun with a 600000 ms tool budget completed all tests successfully, including 10 lobby-live tests. Frontend tests were not rerun: no frontend/generated/protocol changes; the supplied 239-test approval is baseline context, not fresh evidence here.

## Actual Independent Public Consumer Runs

Each requested literal command ran as its own executable surface and exited 0. Normal Cargo output included harmless package-cache/build-directory lock waits from parallel gate invocation; all artifacts remained in the same target. There were no cleanup warnings.

`rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_admin_consumer`

```text
public ActorHandle: unauthorized denial, immediate pause/start barrier, live turn preserved, exact receipt then paused, resume pending denied; real WS and lobby phases agree; socket closed, server/actor joined cancelled, seats released, auth stopped, DB pool closed, temporary directory dropped
```

The actual authenticated socket and public actor-handle exercise returned only after socket close, server/actor abort-and-join assertions, released-seat assertions, auth shutdown, database pool close and explicit temporary fixture drop.

`rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_http_consumer`

```text
process 26648: real TCP create=200, forged-CSRF join=403, ID join=200; same unseated WS received empty snapshot+ack, live seats=1 then2; actor total=4000, repeated grant=false
```

After this output the existing consumer closed its lobby socket, aborted/joined the HTTP server, asserted runtime shutdown returned no pending work, stopped auth, closed the DB pool and returned through temporary-fixture RAII. Exit 0 and absence of fixture cleanup errors confirm that path completed; the consumer itself prints no separate teardown line.

`rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example runtime_consumer`

```text
Public consumer: one shared registry, two live seats, real NLHE hand started; process=6680
Public consumer: shutdown joined actor and invalidated its command destination
```

Its existing fixture asserted empty runtime shutdown, stopped auth and closed the DB pool, then the fixture was dropped. The final public snapshot request failed as expected after actor shutdown. No temporary-database cleanup error was emitted.

## Diagnostics And Architectural Review

Diagnostics were requested on ALL eleven changed Rust paths. `ownership.rs` first returned a daemon timeout after 30000 ms; the other nine original paths returned MCP request timeouts. After the final formatting/test-module patch, diagnostics were requested again on `ownership.rs`, `lobby.rs` and the new `lobby/tests.rs`; all three returned MCP request timeouts. Therefore LSP diagnostics are UNAVAILABLE, not clean. No installation/configuration changes were attempted. Compiler, full test, all-target Clippy and build gates above are actual successful evidence.

Self-review: responsibilities remain with existing owner, handle, attachment, admission, transition, transport, codec, retirement and summary modules; the one new module owns only its regression. Checked settings remain the typed boundary value. No untyped state, new error boundary, escape hatch, defensive fallback, new helper abstraction, parameter bloat, negative-form name or logging was introduced. Existing lifecycle matching was migrated mechanically. No lock guard crosses an await, notification, projection or registry/runtime lock in the changed paths. Only attachment and actor publication write running settings. Separate handle `settings()`/`seat()` calls are individually linearizable, not a new compound-snapshot guarantee.

## Remaining Task20b2 Scope

Not implemented here: `PreparedSettings`, replacement/preflight mailbox requests, eligibility checks, sole-admin grant reassignment, candidate engine validation and no-fail commit, service-side solver/lease preparation for updates, revision/update publication for settings changes, replacement cancellation/race/lease proofs or an update consumer. Existing wire `UpdateSettings` remains rejected. Transfer, terminal close, Task21 membership, Task22 durable gating and UI work are outside this checkpoint. No completed-settings-feature or independent approval claim is made. Parent verification and atomic commit precede the next bounded increment.
