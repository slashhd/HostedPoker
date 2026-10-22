# Task19b Authenticated HTTP Discovery Slice

## Scope And Authority

- Implemented in MAIN only, 2026-10-22. No Git/index/commit operations, worktrees, frontend/configuration/generated-contract changes, or solver-policy changes.
- Read plan task19 and binding C-4/C-6 (also adjacent contracts), task19a-parent-verification.md, task19c44-audit.md, registry/handle/ownership/actor/actor_state/actor_transport/nlhe_transport, DTO views/settings/rest, HTTP headers/auth/state, and existing actor/admission/HTTP support before implementation.
- GET /api/v1/rooms returns existing RestResponse::Rooms with the whole LobbySnapshot. Missing/bootstrap/revoked sessions receive typed 401. Live registered and guest principals need no seat. Existing strict read/header/query validation and JSON/no-store/nosniff middleware remain in force.
- ApiState::new now accepts (RoomRegistry, RequestPolicy). HTTP auth/database are cloned from that registry, avoiding a second mutable room authority or accidentally constructing an HTTP-only registry. Updated both existing constructor call sites.
- Lobby membership is read under its existing owner lock. Running summaries use a new typed public-summary request on the existing 256-entry actor mailbox; the actor reads current members and a card-free RoomGame phase hook. No recipient projection or private game payload is constructed for discovery. NLHE's hook and recipient view share NlheState::public_phase, so Waiting/streets/Settling/ResultDisplay are derived from the same engine progression. Stopped owners have released memberships and report Closed/zero seats.
- Public summary is an explicit DTO allowlist with immutable settings conversion reused from the existing transport. Protected rooms expose only locked=true, never passwords or PHC hashes. No new mutable summary cache or publication history exists.
- Registry state is released before room-owner acquisition; every owner guard is released before any await. Actor reads run at concurrency <=128, within the existing shared 128-job registry budget, with a five-second overall capture timeout and fail-fast mailbox admission. Failed/full actors cause a sanitized error rather than stale count/Waiting fallback.
- Capture revision is a checked canonical decimal sequence allocated by the registry, not a room mutation revision. Results are sorted by room code. Independent rooms provide current serialized observations, not a global simultaneous transaction. This is explicitly documented for later subscription work.
- Task19 remains unchecked/incomplete. No HTTP creation/join mutations, production actor lifetime implementation, or live lobby subscriptions are claimed by this increment. A concurrent worker added runtime code during verification; that work is not owned here.

## Owned Files

New:

- backend/src/api/rooms.rs
- backend/src/ws/lobby.rs
- backend/tests/lobby_api.rs
- backend/tests/support/lobby_http.rs
- backend/tests/support/lobby_actor.rs

Modified:

- backend/src/api/mod.rs
- backend/src/engine/nlhe/view.rs
- backend/src/protocol/nlhe.rs
- backend/src/protocol/README.md
- backend/src/ws/game.rs
- backend/src/ws/nlhe.rs
- backend/src/ws/commands.rs
- backend/src/ws/ownership.rs
- backend/src/ws/mailbox.rs
- backend/src/ws/actor_state.rs
- backend/src/ws/registry.rs
- backend/src/ws/nlhe_transport.rs
- backend/src/ws/mod.rs (discovery's addition is mod lobby; concurrent pub mod runtime is not ours)
- backend/tests/support/actor_fake.rs
- backend/tests/support/auth_api.rs
- backend/tests/ws_security/support.rs

## Commands And Results

All terminal commands used rtk, from MAIN, using shared Cargo configuration without environment/target overrides.

- `rtk proxy cargo --version`: cargo 1.99.0 (5f94df478 2026-08-27).
- `rtk rg --files --hidden -g '*task19*' -g '*plan*' -g 'AGENTS.md' -g '!target'`: rg is not installed/on PATH; used dedicated read/search tools instead. Initial automatically prefixed cmd-style environment command was rejected by PowerShell before execution; subsequent commands used plain rtk invocations.
- `rtk cargo check --locked --manifest-path backend/Cargo.toml --all-targets`: PASS after source implementation, before concurrent runtime additions.
- `rtk cargo test --locked --manifest-path backend/Cargo.toml --test lobby_api`: first compile exposed fixture mistakes (private settlement fields and wire-ID Hash), corrected to public acknowledge/outcome methods and domain IDs. Subsequent initial six tests PASS.
- Regression probe: temporarily replaced NlheGame::public_phase with Waiting, then `rtk cargo test --locked --manifest-path backend/Cargo.toml --test lobby_api actor::independent_rooms_follow_current_actor_occupancy_and_real_phases -- --exact`: expected FAIL, actual Waiting versus expected Preflop. Reverted the probe immediately. The induced panic also triggered the existing temporary-DB cleanup race warning; normal passing runs cleaned up successfully.
- `rtk cargo fmt --manifest-path backend/Cargo.toml --all`: completed. Corrected an initially misplaced crate doc comment and reran successfully. This command can format concurrently appearing modules; no intentional edits to runtime source were made.
- `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test lobby_api -- --nocapture`: final PASS, 7 tests, 0 failures, 2.33 seconds. This is the real HTTP driver: OS-assigned 127.0.0.1:0 listener, Axum app using the same registry/auth/database, actual TCP HTTP requests, typed response decoding, and no-store/JSON/nosniff header assertions. No in-process router-only substitute.
- `rtk cargo test --locked --manifest-path backend/Cargo.toml --test lobby_api --test auth_api --test room_admission --test room_actor --test ws_security --test lobby_counts --test lobby_parts --test lobby_parts_edges --test lobby_wire --test custom_solver_actor`: final PASS, 60 tests across 10 suites, 31.65 seconds.
- `rtk cargo test --locked --manifest-path backend/Cargo.toml --doc`: PASS, 7 doctests.
- `rtk cargo build --locked --manifest-path backend/Cargo.toml`: PASS, 10.10 seconds, including then-current concurrent runtime source.
- `rtk cargo test --locked --manifest-path backend/Cargo.toml`: initial 120-second command timed out; retry with 600-second tool budget reached ws_security with all preceding suites passing, but existing hostile::heartbeat_pings_at_fifteen_and_closes_dead_socket_at_thirty failed with ResetWithoutClosingHandshake (11 passed, 1 failed in that suite). This is NOT a full-suite green claim.
- `rtk cargo test --locked --manifest-path backend/Cargo.toml --test ws_security hostile::heartbeat_pings_at_fifteen_and_closes_dead_socket_at_thirty -- --exact`: isolated rerun PASS, 1 test, 11 filtered out. Final selected regressions also passed all ws_security cases.
- `rtk cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets -- -D warnings`: corrected owned const/style/test-length/indexing/missing-doc diagnostics. Final run is BLOCKED by concurrently added runtime.rs/runtime/ownership.rs diagnostics: no_effect_underscore_binding, option_if_let_else and significant_drop_tightening. Locations moved between runs as those files were edited; latest observed runtime.rs lines108/143/184/191 and runtime/ownership.rs line68. No fixes made outside discovery scope.
- `rtk cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets`: attempted to let warnings remain warnings so tests could be checked; additionally blocked by concurrent tests/runtime_lifetime.rs:30 calling private SessionToken::generate (E0624). Concurrent examples/runtime_consumer.rs also lacked crate documentation. No all-target Clippy success claimed.
- `rtk cargo fmt --manifest-path backend/Cargo.toml --all -- --check`: latest whole-workspace check BLOCKED by concurrently created/edited tests/runtime_lifetime.rs formatting; owned files had already been formatted. No whole-workspace fmt success claimed.
- `lsp_diagnostics`: attempted individually on every owned changed Rust file (and src directory), with retries for API/tests after fixes. Daemon/MCP timed out throughout. Compiler/tests are fallback evidence, not clean-LSP evidence.
- Pure-LOC command below measured all20 owned Rust paths with the required nonblank/non-comment predicate. Counts: view121, protocol/nlhe131, game25, ws/nlhe219, commands64, ownership115, mailbox96, actor_state219, registry196, nlhe_transport172, ws/mod30, lobby94, api/mod58, api/rooms42, actor_fake159, auth_api support152, ws_security support185, lobby_api182, lobby_http104, lobby_actor158. ws/nlhe and actor_state are warning-band files; split their next added responsibility before growing them. All are <=250 pure LOC. Concurrent runtime insertion changes the shared mod count independently.

```powershell
rtk proxy python -c "from pathlib import Path; paths=['src/engine/nlhe/view.rs','src/protocol/nlhe.rs','src/ws/game.rs','src/ws/nlhe.rs','src/ws/commands.rs','src/ws/ownership.rs','src/ws/mailbox.rs','src/ws/actor_state.rs','src/ws/registry.rs','src/ws/nlhe_transport.rs','src/ws/mod.rs','src/ws/lobby.rs','src/api/mod.rs','src/api/rooms.rs','tests/support/actor_fake.rs','tests/support/auth_api.rs','tests/ws_security/support.rs','tests/lobby_api.rs','tests/support/lobby_http.rs','tests/support/lobby_actor.rs']; print('\n'.join(str(sum(bool(line.strip()) and not line.lstrip().startswith(('//','#','--')) for line in (Path('backend')/p).read_text().splitlines()))+' '+p for p in paths))"
```

## Direct Coverage

- Missing cookie, bootstrap and revoked guest denial without metadata.
- Registered and guest unseated empty-lobby reads; canonical decimal revision is decoded through existing strict DTOs.
- Protected custom room remains listed with exact settings/inventory wire conversion and no password/hash/private payload.
- Two independent rooms, differing seat capacities, with live actor occupancy after a join during play; no WS transport attachment is required.
- Real NLHE phases Preflop, Flop, Turn, River, Settling, acknowledged ResultDisplay and Closed. Settlement acknowledgement is the existing trusted dependency test seam, NOT a durable database integration claim.
- All128 rooms returned, unique room identities, one creator seat each, room129 rejected by the existing registry cap.
- Query parameters and duplicate sensitive headers rejected.
- Saturated256-command actor inbox returns503, not copied creation occupancy or a fake Waiting summary.

## Post-Write Review

- Responsibilities: HTTP discovery adapter; registry public capture; shared engine phase projection; typed mailbox integration. No private/unknown payload passes into domain logic. Existing DTO parsing and auth are the boundaries.
- Exhaustiveness: public NLHE progression matches engine betting variants; actor remains generic and has no poker rules. FakeGame implements the required hook, proving no NLHE dependency in RoomActor.
- No unsafe, untyped escape hatches, numeric casts, panic paths, defensive fallback, speculative compatibility shim or logging added. Existing error mappings sanitize internal failures.
- No new production function takes more than three parameters; test round driver is reused across four streets. No destructive-action verification pattern or negative-form identifier added.
- Public API docs and requested lock-order comments retained; tests use Given/When/Then. Regression probe proves real-phase coverage fails for the named bug.
- Source implementation and owned HTTP/regression tests are complete. Remaining gate limitations are shared-workspace concurrent runtime changes, the observed heartbeat flake, and unavailable LSP diagnostics. Parent owns integration/gates/commits and remaining task19 increments.
