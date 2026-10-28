# Run3 Shared-Fixture Composition Recovery

Status: INPROGRESS
Opened actual UTC: 2026-10-27T23:52:53.9302130Z.
Lane limit: 60 minutes from opening (2026-10-28T00:52:53.9302130Z).
Absolute deadline supplied: 2026-10-28T02:08:52Z; unchanged.
Cargo ownership: exclusive to this lane until explicit RELEASED receipt.
Scope: responsibility-based test-support composition and necessary importer wiring only; production/frontend/index/foreign WIP frozen.

## Opening

- Clock command: `rtk proxy powershell -NoProfile -Command "[DateTime]::UtcNow.ToString('o')"`; exit 0.
- Baseline discovery, source reading, and verification pending. No product edits yet.

## Baseline And Composition Map

- Read Task20 lines 433-464, complete composition receipt, wire execution final sections, learnings/issues, actual shared fixtures and importers. No workspace AGENTS.md found.
- Read-only RTK Git: `rev-parse HEAD` exit 0 = `4aa714742df8714cc7a12d1e63cb24d79a434543`; `branch --show-current` exit 0 = master; porcelain inventory captures existing foreign WIP. No index writes.
- At actual UTC 2026-10-27T23:55:42.2887106Z an RTK PowerShell SHA256 comparison of all 382 baseline rows in `task20c3-run3-fixture-composition.md` exited 0, with ZERO changed rows. This verifies the complete per-path baseline there, including index/config/locks and CC6B5D21 private expiry fixture. Staged names empty, Cargo-related process count 0, RUSTFLAGS/CARGO_TARGET_DIR unset. The historical 382 rows are the exact opening hashes for this recovery.
- Special SHA256: index `41F0C1187F9D218082954CC6FA7AE8BA2AD7BB8D75A52CCFD7CE50B55E6EAE52`; Git config `05BECDB83BB897F6103C8D91439E2E9092144EDF5B3955A746FCE4975C12BFDC`; Cargo config `18CAA08F632696861C59E483FB4287A419FBB5169FDA12B9998B7D92DE1311CF`; Cargo.lock `82B4995094CB6A3B3A66341A16381007445637743AE78773A540401962A695ED`; frontend lock `C151ADD00706CAAE46AA8EB30975D62E1B45E6D3C8F22F74C00DBAE47E60796B`.
- One discovery command failed at nested PowerShell quoting before executing; replaced with encoded read-only command, not retried unchanged. No source changed.
- Baseline exact whole-backend strict Clippy command exited 101. Reproduced the ten shared dead-code declarations in both C3 wire targets. Also found TWO frozen private-test `future_not_send` lints in `backend/src/ws/actor_settlement_retry_tests.rs:139,197` (temporary `Fixture::new().await?` chained across `.verify(...).await`). These are outside authorized test-support scope; no production/private-test patch is authorized or made. Full strict success cannot be claimed unless parent separately resolves that frozen baseline.
- Dependency map: C3 wire needs HTTP server lifetime/GET, guest-backed registry fixture, generic authenticated socket transport and command ACK/subscription helpers. C2 additionally needs registered identity/logout, POST/raw replies/RoomService and complete immediate-close scenarios; phase decoding is needed by C2/admin consumers, not C3.
- Execution plan: separate existing owners into reusable private fixture/HTTP/socket cores, keep existing richer facades for older suites, move immediate-close narrative to its own module, select modules at importer roots. No duplicate Http/Table/socket resource owners, public pseudoAPI, cfg gates, dummy uses or suppressions. Existing scenario assertions and cleanup remain intact. Verify each composition stage before widening to requested tests/consumers and final format/build gates.
- LSP remains UNVERIFIED from known prior Rust daemon timeouts; per instruction no repeated retry/install.

## Composition Phase Checkpoint

- Moved sole fixture owner into `support/room_fixture.rs`, existing `rooms.rs` composes registered identity/logout; moved sole socket transport into `examples/support/socket_transport.rs`, existing admin facade retains phase decoding; moved immediate-close narrative into `support/close_immediate.rs`, wire commands remain reusable. Existing C2 roots explicitly select the richer socket and immediate scenario; C3 selects guest fixture/socket transport.
- Moved sole HTTP lifetime/transport owner into `support/http_server.rs`; `lobby_http.rs` now composes that owner with RoomService plus typed/raw POST responses for existing suites. C3 selects the owner directly and consumes raw GET at its typed snapshot boundary. All prior response/header/status checks retained.
- First targeted compile exited 101 for one missed second GET `.snapshot()` importer in observations.rs; repaired that importer with identical typed decoding/status assertion. No test assertion changed.
- `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test room_settlement_failure --test room_close` then exited 0: C2 five and C3 wire three pass, all executed, no ignored/filtered cases.
- Scoped `rtk proxy rustfmt --edition 2024 --config skip_children=true` on exactly 15 touched source paths exited 0.
- Whole-backend strict Clippy after composition exited 101: original ten dead-code errors are gone. It exposed moved-value temporary lifetime false positives (`significant_drop_tightening`) in constructor/runner scopes plus `redundant_pub_crate` on the socket reexport. Frozen private-test two `future_not_send` errors recur unchanged. Will correct only the introduced composition scopes/import wiring, then use scoped strict validation; no repeated broad invocation against the known frozen blocker.

## Scoped Strict Composition PASS

- Constructor and fixture temporaries now have lexical scopes ending at their real last use; moved values are not dummy-dropped. Socket selection lives at each crate root, with direct private imports, not a visibility/reexport workaround.
- Scoped rustfmt on exactly 20 edited/new Rust paths exited 0.
- `rtk proxy cargo clippy --locked --manifest-path backend/Cargo.toml --test room_settlement_failure --test room_close --test lobby_api --test lobby_live --example room_close_consumer --example room_settlement_failure_consumer -- -D warnings`: exit 0, 1.54s. No warnings. The ten original dead-code declarations are removed from C3 composition without removal of existing behavior.
- Baseline broad FAIL is not being retried indefinitely: the recurring frozen private-test signature remains explicitly BLOCKED for the parent. This phase proves the authorized shared-fixture repair only, not whole-candidate approval.

## Affected Integration Suites PASS

- Read each affected integration root before running it, including native C3 proof root/consumer and admission/cancellation/admin/actor/departure/settings/security/idle fixtures. Existing unrelated `expect(dead_code)` attributes in old custom/settings targets are inherited and untouched, not added as part of this repair.
- `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test room_settlement_failure_native --test room_settlement_failure --test room_close --test lobby_api --test lobby_live --test room_departure --test room_admission --test room_cancellation --test room_actor --test room_admin --test custom_solver_actor --test room_settings_updates --test ws_idle --test ws_security`: exit 0. All 118 tests in 14 targets pass; zero failed/ignored/filtered. Target counts: custom1, lobby_api17, lobby_live10, actor12, admin9, admission8, cancellation1, close5, departure7, settings8, wire3, native5, idle20, security12. Compiled 10.26s; longest suite live lobby 30.82s, idle18.81s. Existing real shared-principal burst, cancellation/reply retention, expired auth, socket interruption, bounds and exact completion scenarios all ran.

## Wire Consumer Manual QA PASS

- `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_settlement_failure_consumer`: exit 0, compiled 3.16s. Actual executable printed three receipts, for AfterCommit, BeforeFailure, AfterFailure, each exactly: `native control + authenticated WS observations: <timing>; explicit failure, identical native retry, exact fixture receipt only; observed completion and terminal ordering; owned resources cleaned; no DB durability claim`.
- These are real authenticated TCP/WS scenarios with cleanup-gated output, not copied/mock success output. Fixture-only labels retained; no wire Resume activation or DB durability claim.

## Native Consumer Manual QA PASS

- `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_settlement_failure_native_consumer`: exit 0, compiled 2.02s. Actual five `fixture-only native:` receipts: explicit fail/identical retries/exact success once; pause before failure survives storage Resume; pause during failure survives storage Resume; prior result retained until second exact success; forbidden retry/pending controls mutation-free. Every receipt ends `no DB durability; cleanup complete`.

## C2 Consumer Manual QA PASS

- `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_close_consumer`: exit 0, compiled 3.15s. Actual five scenarios: subscribed true/false immediate Close both ACK then exact terminal, released/reusable fence and same socket lobby/new room, native close/logout and full cleanup; pending false/true deferred Close both exact-fixture HandCompleted before RoomClosed at same committed revision; two-principal scenario A ACK N+1, B legal Fold from delivered context, both completion before terminal, seat released before terminal. Both deferred and two-principal receipts retain `exact fixture receipt only` and `no DB durability claim`. Separate actual teardown line confirms sockets/server/actor/runtime/auth/database cleaned.
- `rtk proxy cargo fmt --manifest-path backend/Cargo.toml --all -- --check`: exit 0. Final candidate-wide format check is read-only; only explicitly edited paths were formatted.

## Other Affected Consumers PASS

- Serialized RTK `cargo run --locked --manifest-path backend/Cargo.toml --example room_admin_consumer`: exit 0, compiled 2.62s; actual phase/authorization/receipt scenario confirms socket closed, actor/server joined cancelled, seats released, auth stopped, pool closed, temporary directory dropped.
- Same command with `--example room_departure_consumer`: exit 0, compiled 2.71s; actual exact cashout/succession/fence reuse, fixture-only commit, remaining-player WS close and server join, actor/auth/pool/temp cleanup receipts. No wire leave or DB durability claim.
- Same command with `--example room_settings_actor_consumer`: exit 0, compiled 2.59s; all actual cleanup booleans true, authenticated WS settings/admission/deadline/blinds proof; existing wire UpdateSettings remains disabled.
- Same command with `--example room_settings_service_consumer`: exit 0, compiled 2.71s; socket/server/runtime/auth/pool cleanup all true, pending outcomes Some(0), auth rejects after shutdown; actual custom/numeric/native update checks. No new API activation.

## Final Verification

- `rtk proxy cargo clippy --locked --manifest-path backend/Cargo.toml --test room_settlement_failure_native --test room_settlement_failure --test room_close --test lobby_api --test lobby_live --test room_departure --test room_admission --test room_cancellation --test room_actor --test room_admin --test custom_solver_actor --test room_settings_updates --test ws_idle --test ws_security --examples --all-features -- -D warnings`: exit 0, 1.06s. All affected integration targets and ALL examples are strict-clean.
- `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --lib`: exit 0, all 93 pass, zero ignored/filtered, 7.62s. Includes single-admin expiry, cancel-reply/exact retry, full/closed retry queues, C2 native Close, rebind FIFO and terminal proofs.
- `rtk proxy cargo build --locked --manifest-path backend/Cargo.toml --all-targets --all-features`: exit 0, 1.09s.
- LSP: UNVERIFIED, known daemon timeout, deliberately not retried/installed per task instruction. Actual rustc builds and strict scoped Clippy pass; not represented as an LSP pass.
- Reviewed actual scoped Git delta and all four new source files. No scenario assertion, timing bound, rate-limit setting, cleanup branch, protocol request, or success label removed/weakened. Only importer composition and HTTP response boundary wiring changed in C3. No new test pins prose or restates source layout; existing runtime scenarios prove the preserved behavior.

## Exact Authorized Path Delta And Responsibilities

- NEW `backend/tests/support/room_fixture.rs`: sole auth/database/registry fixture lifetime and guest identity/admission helpers, extracted from rooms.rs.
- `backend/tests/support/rooms.rs`: existing account-capable facade composing that same Fixture plus register/logout; no second resource owner.
- NEW `backend/tests/support/http_server.rs`: sole real HTTP/WS server/runtime lifetime, bounded raw transport and shared typed snapshot check, extracted from lobby_http.rs.
- `backend/tests/support/lobby_http.rs`: existing mutation-capable facade composing the same server with RoomService/raw+typed replies/POST; Deref preserves existing fixture/address/lifecycle calls.
- NEW `backend/examples/support/socket_transport.rs`: sole authenticated connect/receive implementation and Socket type extracted unchanged from admin_socket.rs.
- `backend/examples/support/admin_socket.rs`: existing admin observation facade composing transport with phase decoding.
- NEW `backend/tests/support/close_immediate.rs`: complete existing immediate-close narrative and its helper functions moved unchanged from close_wire.rs.
- `backend/tests/support/close_wire.rs`: reusable require/command/accepted/subscribe helpers only; selected socket imported privately from root.
- `backend/tests/support/close_deferred.rs`: import selected root socket only; all scenario logic unchanged.
- `backend/tests/support/close_progress.rs`: import selected root socket only; all scenario logic unchanged.
- `backend/tests/room_close.rs`: select account/phase-capable transport and moved immediate-close module; original five tests retained.
- `backend/examples/room_close_consumer.rs`: same explicit C2 composition; original five consumer scenarios retained.
- `backend/tests/room_settlement_failure.rs`: select minimal shared fixture/server/transport; original three tests retained.
- `backend/examples/room_settlement_failure_consumer.rs`: same minimal C3 composition; original three consumer calls retained.
- `backend/tests/settlement_failure_wire/mod.rs`: selected root socket and sole server constructor with scoped fixture move; runner/cleanup/panic/timeout/receipt logic unchanged.
- `backend/tests/settlement_failure_wire/checks.rs`: raw HTTP transport decoded to same RestResponse and shared status/snapshot assertion; no check weakened.
- `backend/tests/settlement_failure_wire/observations.rs`: same HTTP decoding boundary plus selected root socket import; coherence/privacy assertions unchanged.
- `backend/tests/settlement_failure_wire/opening.rs`: selected root socket import only.
- `backend/tests/settlement_failure_wire/scenario.rs`: selected root socket import only.
- `backend/tests/settlement_failure_wire/transitions.rs`: selected root socket import only; pause/advance1200ms/resume remains exactly intact.

## Final Source SHA256 And Size

Measured at actual UTC 2026-10-28T00:04:36.8127366Z by RTK read-only PowerShell; exit 0. Exactly 16 existing baseline paths changed and four new backend paths. All other 366 of the 382 baseline rows byte-preserved, including entire backend/src, frontend, manifests/locks/config/index/HEAD/ref. Staged names empty, process count 0.

| Path | SHA256 | Pure LOC |
| --- | --- | ---: |
| backend/examples/room_close_consumer.rs | 907774CE6CDCA221AB423C7A4A881B6B63A73B70E8DE2B0CDE50CBC05B5C91D6 | 26 |
| backend/examples/room_settlement_failure_consumer.rs | 3AF4742A9DA56E24064C319EF37028C3D2A21AE46A5810D8AC0706CA6F139FA9 | 21 |
| backend/examples/support/admin_socket.rs | 47FB8821DF83E3F82D8858657DB35E8AA1BB4B0E83876C68064AD021FABEF2A9 | 11 |
| backend/tests/room_close.rs | 735D4FB9887AF8B6AD206361EBFF4106080857749E5D0EFA6BED646A4B1092C5 | 39 |
| backend/tests/room_settlement_failure.rs | 63F3D8566BD34D884DE32A66C2AD06671328CC0A555EAD31506E9E14317EC9E9 | 28 |
| backend/tests/settlement_failure_wire/checks.rs | DEF750871B17D1C02EE4A902871CA4E9676490111B70AE922489A108C077F738 | 118 |
| backend/tests/settlement_failure_wire/mod.rs | 42DDFC72E975C6FE2F5ACE934FAB741EDE31744FA97863F039C8B6AC142E30F6 | 100 |
| backend/tests/settlement_failure_wire/observations.rs | CAB5366433357B36843D1540C574A50F5F89FE9B437E02C42A0C9111FB3708FA | 150 |
| backend/tests/settlement_failure_wire/opening.rs | 6FD67C50724D348BDA1B222CA479A6D410C006794306D9A2DF13BF61BA3D9DC9 | 63 |
| backend/tests/settlement_failure_wire/scenario.rs | CD046E32AC66B6177669E8FBD9924A3BA46F365FBF41F5028B179ACD6202BB1E | 195 |
| backend/tests/settlement_failure_wire/transitions.rs | 0E73A8B8DE92320B85A3B936D0498929E03E6C7CA7101891105D2D228DC5C2F1 | 210 |
| backend/tests/support/close_deferred.rs | 29234860D554C7437DC7FE4337DF288E21DDE18EE3EDA93A112B5C8EF9F4553E | 215 |
| backend/tests/support/close_progress.rs | CC3EBCB57615BE3C3644BE4BAB540085D24D98492BD45D0389BE85B9CCCC1770 | 250 |
| backend/tests/support/close_wire.rs | 15AE1A9AF6EBD6A51E1AF61C8CB2D5D38FDD1405901D3E0B6FA0B695E8970007 | 53 |
| backend/tests/support/lobby_http.rs | B2D7E5B5282882E9D2B7E5DA2085B10B14096F1D3FA662A044DFFA48DAE9D47C | 62 |
| backend/tests/support/rooms.rs | 981DCEFD356B7DED096B42AC56610DA817BBE8B870D4E57A2459FCC64B70B6B2 | 33 |
| backend/examples/support/socket_transport.rs | F2BA31EEE9C70C1CAF4750F9F341F6D20FFA180E18AB33AEF022737C736CC9F2 | 39 |
| backend/tests/support/close_immediate.rs | 016A11A5D8B5136445ABBF507D63DA7536ECAEB2AFA61918A4FFD9E09617834E | 162 |
| backend/tests/support/http_server.rs | 491508C7002F1E62BE9491CF19130C750057280AB6295ED7BC721F95B2BEEBAA | 120 |
| backend/tests/support/room_fixture.rs | 64143797800DF1D76D200DD77B3EB6883DF9446457BBB8439D39604179667755 | 107 |

## Nine Adversarial Trigger Classes

1. Malformed input: no new protocol parser introduced; affected existing real HTTP/WS malformed/duplicate-header/oversize/forged-control cases executed in lobby_api/ws_security and passed. Original serde RestResponse parsing retained at immediate typed consumer boundary.
2. Prompt injection: N/A; no LLM/prompt or external natural-language instruction execution surface. External JSON is parsed as protocol data only.
3. Cancel/resume: probed by current native5, library93 (cancelled accepted retry, queue full/closed, pause/close persistence), actor mailbox and cancellation1/idle/security interruption cases. Wire Resume remains rejected; no new wire controls.
4. Stale state: actual newly compiled targets and actual consumers, independently saved outcomes/revisions/prior results, old-hand/stale timer/rebind tests passed; final exact-byte hashes compared to opening baseline. No prior-session success substituted for current execution.
5. Dirty worktree: opening 382 rows all matched preserved source; final 366 non-owned rows identical, exactly authorized 16+4 source delta. HEAD/index/config/locks preserved, foreign WIP never rolled back. Parallel frontend static lane's .omo receipt is outside product ownership.
6. Hung or long commands: every Cargo run bounded by 240000ms tool timeout; actual longest suite 30.82s, all commands returned. Existing 60s C3 scenario, 5s socket/actor and 10s HTTP bounds unchanged. Limitation: no forced hung-process injection; no fabricated forced-kill cleanup claim.
7. Flaky tests: C2 five/C3 three passed both pre-final scope correction and final formatted suite with different completion order; native5/library93/affected118/real consumers passed. Existing virtual-clock rate refill unchanged. No sleep/poll/retry/stress workaround introduced; unlimited-repeat stability not claimed.
8. Misleading success output: actual standalone consumer receipts observed only after the existing cleanup-gated success paths. Every fixture/no-DB label unchanged; strict scoped PASS distinguished from whole-backend strict FAIL. Build/test success is not represented as C3 approval or DB durability.
9. Repeated interruptions: existing repeated client-close, accepted requester cancellation, socket refresh/logout rotation and cancelled preparation tests executed and passed. Limitation: no repeated external process-kill/session-loss injection; async cleanup after forced death not claimed. Artifact-first phase-by-phase receipt guards session metadata loss.

## Architectural Self-Review

- Each extracted module has one fixture responsibility: resource fixture, HTTP server transport, authenticated socket transport, or immediate-close narrative. Facades add the optional account/mutation/phase responsibilities through composition, not duplicate runtime/table/socket owners.
- HTTP raw transport bytes are parsed immediately by the typed response consumer; no unknown JSON enters actor/domain logic. Original exhaustive protocol matches and denied control checks remain unchanged.
- No unsafe/casts/unwrap/expect/lint suppression, speculative fallback, defensive logger, new dependency/configuration, dummy reference or unrelated scenario call added. No new unbounded task or parameter-bloat interface. No cleanup verification code was added; existing cleanup assertions retained as required.
- All touched files meet <=250 pure LOC. Warning band: transitions210, deferred215, progress250. The latter changed only an import; before any future substantive growth split its existing progress observation/completion responsibility, rather than compressing lines. No unrelated refactor performed.
- Existing runtime tests are the regression oracle; no source-layout/prose tests added. Preserved all prior C2/C3 assertion text and real socket/auth/registry/actor/DB cleanup contracts.

## Remaining Blocker

Authorized shared-fixture repair is scoped-strict clean, all affected tests/consumers/build/format pass. Whole-backend strict Clippy is NOT GREEN: its two pre-existing frozen `backend/src/ws/actor_settlement_retry_tests.rs` future_not_send errors at lines139/197 require separate parent authorization/repair. Source editing stops here. No semantic production failure reproduced; no backend/src/frontend/private-test edits, commits, index writes, plan/Boulder/ledger updates or approval claims.

## Final Handoff And Cargo Release

- Status: SHARED_FIXTURE_REPAIR_PASS / WHOLE_BACKEND_STRICT_BLOCKED_BY_FROZEN_BASELINE. Not C3 approval, not DB durability, not full Task20 completion. Parent current-full QA and one independent gate remain outstanding.
- Final RTK encoded read-only preservation command exited 0 at actual UTC **2026-10-28T00:06:12.2914539Z**: all **20 final source hashes match** table; **366 non-owned baseline rows preserved**; **0 mismatches**. Exact product delta: **16 existing paths + 4 new paths**, listed/justified above; this recovery artifact is the only additional lane-owned .omo path.
- Final checkout: master, HEAD `4aa714742df8714cc7a12d1e63cb24d79a434543`; staged names empty; scoped `git diff --check` exit0. Index/config/manifests/locks/frozen core/frontend remain identical to opening hashes.
- Cleanup: actual consumers completed their socket/server/actor/runtime/auth/pool/temporary-fixture teardown receipts; no lane-created script, daemon, listener, background worker, container or temporary external file to remove. Final actual Cargo/rustc/rustfmt/openholdem/room process count **0**.
- **Cargo RELEASED at 2026-10-28T00:06:12.2914539Z.** No further Cargo, formatter or product-source operation will run in this lane. Final receipt/hash read only may follow. Parent may resume serialized Cargo ownership.
