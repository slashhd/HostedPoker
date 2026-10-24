# Task20c1 Recipient Expiry Race

## Bounded Investigation
- Existing native departure WIP is preserved; parent reports HEAD e235a31 and focused baseline 70 passing tests across two suites.
- Read departure publication, departure tests, actor fixtures/run/dispatch/snapshot/authorization, transport, presence, delivery, auth leases/clock/session expiry, real NLHE transport and consumer fixtures.
- H1: guest authority expires between delivery openness and snapshot authorization; distinguish real Forbidden plus missing healthy frame at the synchronous publication seam.
- H2: projection invariant failure causes publication failure instead; distinguish with real NlheGame/NlheTransport and the unchanged fatal invariant test.
- H3: shared auth authority shuts down or expires all recipients; distinguish expired guest versus still-valid later-created healthy guest under the same runtime.
- Planned artifacts: permanent cfg(test) module actor_departure_auth_tests.rs, its registration in actor_departure.rs, and only a confirmed recipient-boundary fix in actor_departure.rs. No production auth hooks, extra authorities, sleeps, routes, engine changes or configuration changes.
- Lifetime plan: unique TemporaryDatabase; capture observations without assertions, drop actor/deliveries/handles, shut down auth, close pool, drop registry/service/database/disk, then assert. No temporary instrumentation or detached process is planned.

## Evidence
- RED command (run twice, actual nonzero test execution): `rtk cargo test --locked --manifest-path backend/Cargo.toml --lib ws::actor_departure::auth_tests::departure_publication_continues_when_recipient_expires_during_authorization -- --exact --nocapture`
- First RED: 0 passed / 1 failed / 63 filtered, 0.48s; `publication failed: Err(Forbidden)` (RTK recall c0dc1c2866c2).
- Second RED: 0 passed / 1 failed / 63 filtered, 0.50s; `publication failed: Err(Forbidden); healthy frame present: false`; explicit `$LASTEXITCODE` = 101 (RTK recall 0fff4f22b164).
- Both pre-failure observations passed: initially both leases valid; afterwards actual expired lease's `wire_snapshot` returned Forbidden, healthy lease remained valid, expired delivery had no frame.
- Clock: expired guest created at second 10, healthy guest at 11; shared production guest TTL 86400. Arm only after setup at 86409; first armed clock read returns 86409 and advances to 86410, so `is_open` accepts expired guest but snapshot authorization denies it. Publication is synchronous on the current-thread test runtime, with no awaits/sleeps while armed.
- Confirmed fix: exhaustive match closes only Forbidden recipient; explicitly propagates every other ActorError, including Invariant and Engine. Snapshot batching and all existing fatal-test assertions are retained.
- Initial LSP requests for both changed Rust paths timed out (one daemon timeout, one MCP request timeout); these are not clean diagnostics.

## GREEN And Focused Gates
All commands ran from the main checkout with timeout 600000ms and the existing backend target. No dependency, flag, configuration, staging, commit or worktree changes.

| Command | Result | Exit |
| --- | --- | --- |
| `rtk cargo test --locked --manifest-path backend/Cargo.toml --lib ws::actor_departure::auth_tests::departure_publication_continues_when_recipient_expires_during_authorization -- --exact --nocapture` | 1 passed, 63 filtered, 0.52s | 0 |
| `rtk cargo test --locked --manifest-path backend/Cargo.toml --test room_departure --lib` | 71 passed, 2 suites, 5.86s (64 library + 7 departure) | 0 |
| `rtk cargo test --locked --manifest-path backend/Cargo.toml --lib ws::actor_tests::departure_tests` | 4 passed, 60 filtered, 0.79s; includes unchanged `post_release_projection_failure_is_actor_fatal_and_has_no_accepted_receipt` | 0 |
| `rtk cargo test --locked --manifest-path backend/Cargo.toml --test room_departure --test room_release --test room_actor --test room_admin --test room_admission --test room_cancellation` | 46 passed, 6 suites, 21.32s | 0 |
| `rtk cargo test --locked --manifest-path backend/Cargo.toml --test room_departure` | 7 passed, unfiltered, 1.35s | 0 |
| `rtk cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets -- -D warnings` | No issues found | 0 |
| `rtk cargo fmt --manifest-path backend/Cargo.toml --all -- --check` | Clean | 0 |
| `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_departure_consumer` | Built and exercised actual native Rust consumer plus authenticated remaining-player WS observers | 0 |

The unchanged regression passed after only recipient-error classification changed: publication succeeds, expired lease still returns real Forbidden and receives no frame, healthy lease remains valid and receives a deserialized StateChanged RoomUpdated addressed to its own player. This is a private synchronous publication-helper proof, not an actual mailbox departure with an armed clock. Actual departure/task lifetime and fatal invariants are separately covered by the integration and existing fatal gates above.

## Actual Consumer Output
```text
native departure: revision 3; exact cashout 2000; oldest connected over older held/younger connected; WS role/connected coherent; old controls denied/new pause,resume,start accepted; global fence reused
exact fixture commit only: paused admin cashout1990 retains result; next BB 3->1/button-SB3; departed seat2 excluded; no DB durability claim
remaining-player authenticated WS observers closed; HTTP/WS server joined
actor joined; auth stopped; DB pool closed; registry, leases and temporary database dropped; native only, no wire leave or DB durability claim
```

## Scope, Lifetime And Review
- Only Rust writes: actor_departure.rs and new actor_departure_auth_tests.rs. The existing actor_departure_tests.rs, including fatal assertions, was not edited. No production auth, engine, API, role, seat-lease or native-no-wire semantics changed.
- Git object hashes captured before and after for all 21 original backend WIP paths: only actor_departure.rs changed (ad5d2c5dc7e071dd0f64907ad613538e42ea3ec0 -> fc66c34f5d7d8529906ced7dc70c8301113d270d). All 20 other original paths are byte-content unchanged. New regression module hash: 58fbd4fc4ceb912bee0c24161617e4b4a46bfa0a.
- Rust size: actor_departure.rs 176 physical / 171 nonblank noncomment lines; regression module 150 physical / 143 nonblank noncomment lines. Largest new test is 95 physical lines, below the function limit; production publication is 37 physical lines.
- Responsibility review: departure transition/publication stays in its existing module; clock-boundary auth regression stays in the cfg(test) module. Typed real auth leases and typed decoded wire events cross the tested boundaries. Error match is exhaustive, with no ignored catch-all, panic catch, stale authority resurrection, production escape hatch, speculative fallback or added logging.
- Regression cleanup occurs before assertions, including RED: async observation scope drops actor, handles and deliveries; auth shutdown joins its runtime; SQLite pool closes; registry/service/runtime/database/disk drop before assertions. Unique random temporary DB paths prevent shared-file interference. No Windows OS32 cleanup error was observed.
- LSP was requested on both changed Rust paths after edits and retried; every request timed out (daemon 30000ms / MCP timeout). Diagnostics are unavailable, not clean. Successful all-target Clippy supplies compiler coverage but does not erase that tooling limitation.
- First fmt check reported only formatting in the two owned Rust files; applied its formatting through apply_patch, then fmt passed. Two initial read-only git-status attempts were blocked by a shell-prefix rewrite using unsupported PowerShell `&&`; the direct executable invocation worked. Neither failed attempt changed files.
- No temporary debug hooks, environment overrides, servers, scratch scripts or journal file were created. This requested note is the retained evidence ledger.
- Full backend suite and independent review remain with the parent. This is no approval or Task20 completion claim.
