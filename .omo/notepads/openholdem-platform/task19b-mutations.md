# Task19b HTTP Room Mutations

## Scope And Integration

- Implemented in MAIN only: `C:\Users\leovo\Desktop\Programmieren\HostedPoker`. No Git/index/commit, worktree, dependency/configuration, frontend/generated-contract, or fixer-owned runtime/creation/test edits.
- Read actual API mod/rooms/headers/auth/error, auth CSRF/password/clock contracts, protocol REST/settings/scalars/errors, runtime/registry/admission/settings/handle/mailbox, real lobby/auth/runtime fixtures, and discovery/runtime/boundaries task notes before implementation.
- New public composition: `api::router(state.clone()).merge(api::room_mutations::router(state, rooms))`, where `state = ApiState::new(registry.clone(), policy)` and `(rooms, owner) = RoomRuntime::start(registry.clone())`. Retain the owner beside AuthRuntime. Serve with `into_make_service_with_connect_info::<SocketAddr>()`. Shut rooms down before auth and DB. The executable remains the existing foundation executable; this slice exposes the production router and proves its startup composition rather than inventing deployment configuration.
- POST `/api/v1/rooms`, `/api/v1/rooms/join-by-code`, `/api/v1/rooms/{id}/join` consume strict existing `RestRequest` variants and return `RestResponse::JoinedRoom` with actual registry/actor room and incarnation IDs. No cookie rotation, invented counts, fake acknowledgement, membership/admin feature, or durable settlement integration.
- Existing `RequestPolicy::check` remains the sole Origin/JSON/constant-time token-CSRF checker. The new crate-internal `RequestPolicy::checked_token(proof)` consumes bounded MutationProof, calls that checker, and returns the checked token. Runtime/registry then authenticate the actual session. `headers::proof` alone is explicitly not treated as authorization.
- Transport peer comes only from ConnectInfo; strict existing header/query rejection is reused. Body reads are bounded to 16384 bytes. Credential-bearing decoded text and accepted/rejected DTO password strings use Zeroizing, following the existing auth adapter. Parsing and failure responses never echo submitted data.
- Added `JoinTarget::Id(RoomId)` and a direct current-room lookup in the registry's existing selector match. Exact `Room(RoomIdentity)` and `Code(String)` paths are preserved. No lobby scan, client incarnation field, or second admission authority. REST ID path/body equality is checked before service admission; malformed UTF-8 Path extraction uses `Result<Path<String>, PathRejection>` and returns typed JSON.
- Automatic/numeric intent uses existing checked automatic chip settings; Numeric requires `visualsEnabled=false`. Custom exact counts remain custom internally even when visuals are disabled; discovery then correctly exposes Numeric without inventory. RoomSettings::parse enforces existing name/layout/blind/buy-in/custom constraints. Rejoin cannot reset inventory or grant again.
- Error mapping uses existing typed vocabulary: invalid settings400, invalid buy-in400, password403, unknown room404, full409, creation/password/resource rate429, internal/stopped runtime503. Auth errors retain their existing mapping. Parser protocol mismatch is preserved.

## Axum Merge And Headers

- Context7 Axum documentation confirmed that merging MethodRouters with two custom fallbacks panics, and Router merge permits only one router fallback.
- Mutation router deliberately installs no root fallback and no method fallback on shared `/api/v1/rooms`; discovery already owns both. Only the new join paths install their own typed405 method fallback. The common no-store/nosniff response middleware was extracted from api::router and reused without changing its behavior.
- Real TCP tests instantiate the merged router and exercise GET/POST at the common URI, unsupported PUT, join GETs, malformed-UTF8 join method fallback, and unknown paths. All observed responses decode as existing strict REST JSON, including405 and400.

## Files

- New implementation: `backend/src/api/room_mutations.rs`, `backend/src/api/room_mutations/input.rs`.
- Narrow production integration: `backend/src/api/{mod,error}.rs`, `backend/src/auth/csrf.rs`, `backend/src/ws/{admission,registry}.rs`.
- New HTTP scenario modules: `backend/tests/room_mutations/{scenarios,security,policy}.rs`.
- Test integration: `backend/tests/lobby_api.rs`, `backend/tests/support/{lobby_http,rooms}.rs`. Root plan filters are small wrappers; scenario bodies live separately. Lobby HTTP fixture now retains one real RoomRuntime, composes the mutation router, and joins room shutdown before auth/DB close. Auth fixture accepts a trusted injected clock for expiry tests, retaining SystemClock by default.
- Public independent-process proof: `backend/examples/room_http_consumer.rs`.
- Updated existing transport documentation: `backend/src/protocol/README.md`.

## Coverage

- Ten new HTTP tests plus seven existing discovery tests, all real OS-assigned ephemeral TCP listeners and the actual SQLite/auth/registry/RoomService actors.
- Registered and guest creators; two independent live rooms; ID admission; exact response lifetimes; actor-backed occupancy; idempotent HTTP rejoin; public actor admission proof of one2000 stack and4000 total; server-wide foreign-room seat conflict.
- Protected code join missing/wrong password; successful code join; protected ID/code full-room refusal; ten alternating ID/code password failures consume the same principal budget and prevent a subsequent correct password from bypassing429.
- Custom physical inventory `[0,4,19]` for denominations `[1,25,100]`, fixed2000 bounds; custom numeric retains exact settings with no inventory; explicit numeric creation/discovery; invalid cross-field settings and numeric/visual contradiction.
- Anonymous, bootstrap, revoked and genuinely expired guest credentials; forged CSRF, foreign Origin, wrong content type, duplicate Origin/cookie/CSRF on all three mutation routes; unknown nested field, malformed JSON, wrong endpoint variant, protocol mismatch, query, oversized body, malformed-UTF8/noncanonical ID paths, path/body mismatch, invalid buy-in and unknown ID/code.
- Typed sanitized JSON and no-store/JSON/nosniff checks run in the shared TCP response decoder. No HTTP-only response-drop test was added; existing real actor/runtime cancellation, queued-join ownership and dropped-reply suites ran in the full regression gate. No new subscription or durable-settlement claim.

## Commands And Results

All terminal commands used rtk in MAIN and normal shared lean `backend/target`, with no target/environment overrides. Parallel Cargo commands briefly queued on the shared package/build locks.

```text
rtk proxy cargo check --manifest-path backend/Cargo.toml --locked --lib
rtk proxy cargo test --manifest-path backend/Cargo.toml --locked --test lobby_api -- --nocapture
rtk proxy cargo test --manifest-path backend/Cargo.toml --locked --test lobby_api creation_discovery_and_live_counts_follow_actor_state -- --exact --nocapture
rtk proxy cargo test --manifest-path backend/Cargo.toml --locked --test lobby_api code_join_does_not_bypass_password_or_capacity -- --exact --nocapture
rtk proxy cargo test --manifest-path backend/Cargo.toml --locked
rtk proxy cargo clippy --manifest-path backend/Cargo.toml --locked --all-targets -- -D warnings
rtk proxy cargo fmt --manifest-path backend/Cargo.toml --all -- --check
rtk cargo build --manifest-path backend/Cargo.toml --locked
rtk proxy cargo run --manifest-path backend/Cargo.toml --locked --example room_http_consumer
```

- Initial library check passed. Initial lobby suite passed14 tests; final targeted suite passed17 tests in5.00s. Both exact plan filters passed individually, one test each,16 filtered out.
- Full locked backend test run passed357 tests in total:46 library tests,304 integration tests,7 doctests. No failures/ignored tests; includes existing WS security/heartbeat, runtime cancellation/capacity/order, admission races, real actors, protocol contracts and auth/storage regressions. Concurrent fixer's runtime_limits test was present and passed; it was not edited.
- Final all-target Clippy with warnings denied, full formatting check, and locked build each exited0.
- Scoped formatting used `rtk proxy rustfmt --edition 2024 --config skip_children=true` with the14 owned Rust paths, avoiding formatting fixer-owned child modules. Final full format check was read-only.
- Initial scoped Clippy exposed local style/test issues: semicolon, public-doc paragraph, needless pass-by-value, JSON indexing, empty-string/assert style, and a temporary non-Send fixture expression. They were corrected without lint suppressions. The independent example then exposed main length and significant-drop diagnostics; two actual guest callers now share its auth helper and setup handles have explicit short ownership scopes. No assertion was removed or weakened. Final all-target Clippy passed.
- Independent executable ran successfully twice; final process40196 printed: `real TCP create=200, forged-CSRF join=403, ID join=200; live actor seats=2, total=4000, repeated grant=false`. It used one disposable DB and registry, real listener/HTTP requests, and public actor admission/read APIs. It aborted and joined its server, joined runtime shutdown, shut down auth, closed DB, and allowed entropy-qualified temporary fixture cleanup. No credentials were printed or debug artifacts retained.
- Exactly one LSP diagnostic attempt per changed Rust file was made, in parallel batches. All14 requests timed out, including explicit daemon30-second timeouts. No clean-LSP claim or retry loop; compiler and all-target Clippy are the honest fallback.
- Pure LOC measured using `rtk proxy python -c` with the required nonblank/noncomment predicate: api/mod61, api/error100, api/room_mutations130, input91, auth/csrf110, ws/admission44, ws/registry201, lobby_api191, lobby_http122, rooms fixture128, scenarios199, security191, policy136, example160. All <=250. Registry201 is in the warning band; split selector/identity responsibilities before materially expanding it again.

## Architectural Self-Review

- Responsibilities are mutation HTTP adaptation, settings/password conversion, shared policy/error translation, current-room selection, isolated HTTP scenarios and a public consumer. No unrelated runtime refactor.
- Untrusted input is parsed through existing strict DTOs then existing checked password/settings/money/ID types. No untyped domain payload or client identity/award authority crosses the boundary.
- Chip modes/timers, runtime/admission errors and discarded request credentials use exhaustive matches. Endpoint mismatches funnel all remaining variants into exhaustive credential disposal before rejection.
- No unsafe, unchecked casts, unwrap/expect, lint suppression, second checker/limiter, speculative compatibility, production one-off abstraction, parameter-bloat function, redundant post-delete verification, negative-form identifier, or added logging.
- Tests assert real outcomes, not prose/constants. Manual TCP usage and public actor accounting were observed. Credentials do not rotate during room operations; stale/repeated admissions use the same authenticating owners.
- Task19 remains incomplete pending parent-owned live lobby subscription integration and independent final gate. This is not a parent19 DoneClaim.
