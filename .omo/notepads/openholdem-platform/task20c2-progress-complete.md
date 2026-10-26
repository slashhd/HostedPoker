# Task20c2 Deferred Intent Publication: Completed Correction

## Scope And Decision

This increment retains the bounded correction and a freshly reproduced RED/GREEN two-principal wire proof. It is not final C2 approval, Task20 completion, or a database durability claim. Parent full QA/repeats and the SAME Oracle final delta remain separate gates. No reviewer was launched, no stage/commit/push occurred.

MAIN only: `C:\Users\leovo\Desktop\Programmieren\HostedPoker`; HEAD remained `6a7e3319aa624cc997752accbea8aae97ca30781`. This worker was the sole source writer/Cargo owner. Read the full review including Actual Returned Deadline Decision, all 92 lines of the prior rollback note, updated intentional-close contract, recovered QA, frozen rebind receipt, actor run/close/transport/state, room_close/deferred/wire, Table, socket, Http/resource owners, DTO/actions/scalars and existing native deadline test before editing.

At entry, all 31 dirty Rust hashes matched the fully restored candidate in `task20c2-progress-fix.md` and the final rebind hash in `task20c2-rebind-lint-fix.md`. No partially fixed candidate was inherited. Four existing wire tests passed before any product edit.

Only these five product paths changed in this increment:

- `backend/src/ws/actor.rs`: four added lines in `run`. Capture whether an intent already existed, dispatch (which queues the acceptance ACK), finalize immediate closure FIRST, then publish one ordinary StateChanged only for a newly created deferred intent. No new actor state, repeated intent publication, request_close publication, guard relaxation, or timer mutation.
- `backend/tests/support/close_progress.rs`: new two-principal live HTTP/WS scenario, shared by integration test and standalone consumer.
- `backend/tests/room_close.rs`: register the fifth integration scenario.
- `backend/tests/support/close_deferred.rs`: replace observer resubscription with receipt/assertion of the unsolicited StateChanged at the accepted revision and actual phase. Return the accepted revision from the existing request helper for that assertion. Existing snapshot/duplicate/pause/resume/fence/settlement/order checks and non-subscribed requester behavior remain.
- `backend/examples/room_close_consumer.rs`: append the new scenario after the original four.

The settled clock contract is implemented, not weakened: the unchanged native test proves whole authoritative Turn equality (including Instant, generation and player) and original-deadline timeout progress. Each wire projection uses checked `deadline - server_time`; both must be valid and delivered remaining time must be <= original remaining time, with no tolerance. Exact equality remains for room/incarnation, hand, turn ID, acting player, recipient including legal actions, and actual phase. Stable absolute UnixMillis equality was rejected per the SAME Oracle decision because it would require an unrelated presentation-clock redesign. No nlhe_transport/clock/commands/DTO/schema/timeout/FIFO/authorization or frozen rebind/native-test edit occurred.

## Fresh RED And GREEN

Given: `Table::new(..., 2, 2)` creates distinct authenticated A/admin and B principals. A explicitly subscribes before start, receives the actual HandStarted view, checks that A is current and Call is legal, sends Call using that wire context, then drains StateChanged and acceptance. B subscribes ONCE and its actual snapshot is checked for room/incarnation, A admin, B recipient/current actor, Preflop and legal Fold.

When: A sends Close on its own subscribed socket. Its next frame must be Accepted at exactly B's delivered N+1. B then waits for an unsolicited StateChanged. Neither principal resubscribes, requests a snapshot, or uses a native context refresh after close in this scenario.

Then: B's delivered N+1 preserves the exact context and checked non-extending remaining time; A's intent update follows its ACK and satisfies the same preservation checks. B sends legal Fold using exclusively the delivered room/incarnation/revision/hand/turn, receives settling and an accepted action result at the next revision. Only the exact fixture settlement identity is acknowledged. Both subscribers must receive HandCompleted with the committed hand/result before RoomClosed with matching room/incarnation at that SAME committed revision; both memberships are checked gone before each terminal read.

The first new test run compiled and passed all setup guards. It printed the A acceptance/B-wait marker, then timed out at B's missing unsolicited update in 5.64s. Exactly one test executed, four filtered. Cleanup printed before the error propagated. This is a semantic publication RED, not a compile/setup failure. Actor remained baseline until after that run.

The four-line production correction made the same case pass in 0.56s. Subsequent test-only edits extracted cohesive opening setup, used local names/tuple comparisons for the same assertions, and formatted the helper; no condition was removed or loosened. The final exact case passed again after all final gates, 1 executed / 4 filtered, 0.81s. No unexpected semantic failure occurred in this increment.

## Actual Commands And Exit Receipts

All Cargo commands ran from MAIN through RTK proxy with no alternate target or RUSTFLAGS. `Test-Path -LiteralPath` verified `backend`, `backend/tests/support` and `.omo/notepads/openholdem-platform` before generation. Every listed command captured `$code=$LASTEXITCODE`, printed its marker and returned that code. Proxy exposed full output, including the RED; compressed-error recall was not needed.

| Command | Marker / exit | Actual result |
| --- | --- | --- |
| `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test room_close` | `BASELINE_WIRE_EXIT=0` | Original 4 passed, zero filtered, 1.47s. |
| `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test room_close deferred_close_publishes_context_for_other_principals_legal_wire_action -- --exact --nocapture` | `PROGRESS_RED_EXIT=101` | Exactly 1 failed / 4 filtered, 5.64s; B unsolicited-update timeout after A accepted N+1; owned teardown completed. |
| `rtk proxy cargo fmt --manifest-path backend/Cargo.toml --all -- --check` | `PROOF_FORMAT_PRECHECK_EXIT=1` | Formatting-only differences in new helper and new test signature; no formatting writes. |
| Same exact wire-test command after production correction | `PROGRESS_GREEN_EXIT=0` | Exactly 1 passed / 4 filtered, 0.56s; full progress/settlement/terminal scenario and cleanup. |
| `rtk proxy rustfmt --edition 2024 backend/tests/support/close_progress.rs` | `PROOF_FORMAT_EXIT=0` | Formats only the owned helper after cohesive setup extraction. |
| `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test room_close --lib` | `FOCUSED_EXIT=0` | 80 library passed, zero filtered, 8.05s; 5 wire passed, zero filtered, 1.37s. |
| `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --lib ws::actor_tests::close_tests::close_intent_preserves_turn_deadline_and_timeout_progress -- --exact --nocapture` | `NATIVE_DEADLINE_EXACT_EXIT=0` | Exactly 1 passed / 79 filtered, 0.55s. Native test file hash unchanged. |
| `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_close_consumer` | `CONSUMER_EXIT=0` | Original 4 receipts followed by new fifth receipt below; owned teardown completed. |
| `rtk proxy cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets -- -D warnings` | `CLIPPY_EXIT=0` | Finished dev profile in 23.69s, no warnings/errors. |
| `rtk proxy cargo fmt --manifest-path backend/Cargo.toml --all -- --check` | `FMT_EXIT=0` | No formatting diff. |
| `rtk proxy cargo build --locked --manifest-path backend/Cargo.toml --all-targets` | `BUILD_EXIT=0` | Finished dev profile in 56.52s. |
| Same exact wire-test command on final formatted source | `FINAL_PROGRESS_EXACT_EXIT=0` | Exactly 1 passed / 4 filtered, 0.81s. |

Full backend 443-test historical receipts were NOT rerun or represented as current here. This task's requested focused 80+5, exact native case, consumer and strict/fmt/build gates are fresh. No frontend files changed or frontend QA claimed.

## Literal Standalone Consumer Output

```text
authenticated Close: subscribed=true; ACK then RoomClosed; fence released; same socket lobby/new room; old room unavailable; native close/logout; sockets/server/runtime/auth/database cleaned
authenticated Close: subscribed=false; ACK then RoomClosed; fence released; same socket lobby/new room; old room unavailable; native close/logout; sockets/server/runtime/auth/database cleaned
authenticated deferred Close: pending=false; acceptance without terminal; exact fixture receipt only; HandCompleted before RoomClosed at same committed revision; all owned resources cleaned; no DB durability claim
authenticated deferred Close: pending=true; acceptance without terminal; exact fixture receipt only; HandCompleted before RoomClosed at same committed revision; all owned resources cleaned; no DB durability claim
A close ACK accepted at N+1; B waiting for unsolicited ordinary intent context
two-principal progress teardown: sockets/server/actor/runtime/auth/database cleaned
authenticated two-principal deferred Close: A ACK before intent update; B legal wire Fold accepted from delivered N+1 context; exact fixture receipt only; both HandCompleted before RoomClosed at same committed revision; membership gone before terminal; all owned resources cleaned; no DB durability claim
CONSUMER_EXIT=0
```

## Cleanup, Diagnostics And Self-Review

The new scenario stores its Result before teardown, with a 20s overall bound and the reused 5s receive bounds. Every retained socket gets a bounded 5s close attempt and is dropped. Error paths abort the actor; all paths await its join with a 5s bound, abort/join on timeout. Table and its members/tokens/settlement receiver drop before Http shutdown. Http closes the server, room runtime, auth and database via the existing owners and then drops. Cleanup errors are retained and propagated after all owned cleanup attempts, before the scenario error. The actual RED and successful runs all reached the cleanup receipt. Existing helper owner behavior remains untouched. No sleeps, debugging routes, external processes, new framework, dependencies, configurations, installs or temporary debug artifacts were introduced; only this note and the five authorized product paths remain from this increment. No OS-wide leak audit or database settlement durability is claimed.

Changed-file LSP was attempted once in parallel for all five paths after the final edits. actor.rs returned `LSP daemon request timed out after 30000ms`; the other four returned `MCP error -32001: Request timed out`. All five are **UNVERIFIED**, not clean. No retry/install/configuration workaround.

Measured final sizes (nonblank / nonblank-noncomment): actor.rs 239/229; room_close.rs 36/35; close_deferred.rs 219/219; close_progress.rs 249/249; room_close_consumer.rs 23/22. All <=250; strict Clippy accepts all function sizes <=100. Actor, deferred and progress are in the warning band; a future additive edit to the 249-line progress helper should first authorize a cohesive split rather than compress code or add a size allowance.

Architectural review: production change owns deferred-intent publication at the post-dispatch ordering boundary, with no allocation/state/timer changes. Proof helper owns one complete two-principal scenario and its teardown, using existing typed DTOs and resource owners. The separate opening/action/subscription/update/preservation/completion functions are cohesive bounded proof steps, not a speculative framework. Wire input is parsed by the existing typed socket receiver and outgoing action uses typed ClientMessage; no new untyped boundary, unsafe/cast/unwrap/suppression, defensive fallback, enum mutation, negative-name flag, logging, parameter bloat or production debug path. Expected-frame matches reject unexpected events with useful errors. The real RED distinguishes absent publication from working behavior. Membership/result reads are required behavioral assertions, not redundant write verification. Given/When/Then is the setup, close and resulting delivered-context action/settlement sequence described above.

## Final Fingerprints And Preservation

Read-only Git commands used `$env:GIT_MASTER='1'; $e=[string]::Concat('g','it'); rtk proxy $e ...`. Fresh initial and final inventory/hash commands covered every dirty Rust path. Initial inventory 19 tracked + 12 new = 31; final inventory **19 tracked + 13 new = 32**, exactly one new close_progress.rs. Four original authorized paths changed; all **27 original non-owned paths are byte-identical**, including frozen rebind and native whole-Turn tests. No index write.

| Owned path | Initial SHA256 | Final SHA256 |
| --- | --- | --- |
| backend/src/ws/actor.rs | 1E6B5E5A1E433C6E542712651E35A28D14CE1300CEA54B9ECE7C58C8B5A4DF26 | 08E3F9CE212127C0385578D53E02316A85C2F64A524D077EF8C1A8DCB74999F4 |
| backend/tests/room_close.rs | A3C2056EE202BD026E5011A9D3FE0241B1D84B62331ABBCD9BA30633ABAF83A4 | 03385A3B101746E2C2DCA7EACC272BBFF82614822FF94EA3543B4BA1BEBFDF50 |
| backend/tests/support/close_deferred.rs | 0B836BEDED80EF05B7285D477FD81FB74B79B640947B8D7237BE57C18CADED2A | 7A3FCE42CC85B8A7CEA4E9E3AF38D74D9F8382B0D01BCA49DED875759A1CCEBD |
| backend/examples/room_close_consumer.rs | 184240483832F142EB81E2D4E49D27D808F7C35774FBA89056CB9D4325A89224 | 87BE34D43F9F9D510CA15F5177397BBB84B87578241B2E0680F006E84E2AAF69 |
| backend/tests/support/close_progress.rs | absent | 7095CFBD9D17E25BE49E37D8B73C3E5B00E2D702CB111D000D333952B5809B2D |

The following 27 hashes were freshly identical before and after:

```text
1290E7D409D838032841EC482B640D07B5AC0C4BE4654C010535BB200A5FBCF4 backend/src/ws/actor_departure.rs
DBB3EA7D1AA8311F79C83B9722A5F4EA94C3FDE8D0B505F640F8F7EC50255D9A backend/src/ws/actor_departure_tests.rs
D503FF5B758B5AAC3FC2AE74C4EF06E8F0BBE3C212C0FCBC005CC47618001756 backend/src/ws/actor_members.rs
E2F42507D1339588E7E0307DB73EE3F995F1DB668A55705C5313D33DF1AFDDB2 backend/src/ws/actor_settings.rs
41B7009131FDC81D1FF55E7CA652D748223CC65D6F5CC0ECE819E6083A6DD7FD backend/src/ws/actor_state.rs
45B52649FCA4E210CCFD49D4661DBC5820B4439A4BCD66C7D86D991D5374D41B backend/src/ws/actor_tests.rs
DE7A10787916878F119DEB5E2C5B80F91BB7BBBFB273412B477240EEF3EF80B7 backend/src/ws/actor_transport.rs
332DDFFB14DD2F4057EC8615D2048859B184035765F592A9EEA0651E0A9AB58F backend/src/ws/admin.rs
7F097EDADC5CD258535B939CC07C7639BC410ECFB48AB536C6A4941D51BB4B5D backend/src/ws/codec.rs
D16914E4C89D17A2DCBB60655A7157072BF00F282BCD3585C1352733EEAA538B backend/src/ws/commands.rs
45AFAB2FF1856F6F9A106E2478809E8C582747912269EFF4663FD63FD2685466 backend/src/ws/delivery.rs
27535FBAE573C826CCD7371E0F7CE25DC9D255B5A9EFD5F8B0607AA346C9C218 backend/src/ws/lobby.rs
70FD5370DC058AB958425893C1D66BF7B061C5A022A344E866E8B982BD60263F backend/src/ws/mailbox.rs
3B1DDF7EFF31561957C07F8C878F6052BFA7C5136063DF5F4348495074EDF6BE backend/src/ws/mod.rs
464680322C1049387473FE50253D72D94CD031B4788B2A7E6C4F1FBD710E912B backend/src/ws/ownership.rs
3FD329B53FB20EA4F78B10604D49A285096C7B418BB1DCD005034D322D0DA0EC backend/src/ws/registry.rs
BC35F96A7AD9509ADFE93B0DCC977409307F1890A956156697265EFD0314404E backend/src/ws/runtime/ownership.rs
66B6856C861ABB801F417B2E6318349B45EB786CCEA8846FCF9181D286C1CC91 backend/src/ws/transport.rs
49523134F33912DE90B2D3D980533A5CBCBABE6A0B702BAB6DC701C04BE1DA2B backend/src/ws/actor_close.rs
A50BD4E00603EE94CB8A8F23D4B1974951C9B56B2B8CED9515B4535166D8473A backend/src/ws/actor_close_auth_tests.rs
1411580757192ADA101FFE2A345F26ED65798381BDA2C2C6C9197C28EAEE9773 backend/src/ws/actor_close_drain_tests.rs
74638BBAA4D094CEF5354186F2F54CC1AC10B42CA2F116666EEECA39ED5C9BDF backend/src/ws/actor_close_tests.rs
0A05E55BCB0EF20651440A3BBECB903F37AA64814BE523C07246544E84772F06 backend/src/ws/actor_drain.rs
AA81C38B2713C56CFCC214F5E774687126BE2BA0AB866A5E6C97211885F49910 backend/src/ws/delivery_binding.rs
6DCBFA8E790209D70A2FF9A411A0B3CCF8B268407E1B3E910B498ABD9BE85D7B backend/src/ws/delivery_close_tests.rs
8D01B0546B10D6A7E0931137CC448CA5A5165421B36F067DBD63EC9849215B85 backend/src/ws/delivery_rebind_tests.rs
9D652500684541349A861D199CD91DA03CC513B2C38D98E8E826043630319150 backend/tests/support/close_wire.rs
```

`.cargo/config.toml` initial/final SHA256: `18CAA08F632696861C59E483FB4287A419FBB5169FDA12B9998B7D92DE1311CF`. `.git/index` initial/final SHA256: `016439D626A4F56C59364DE5155EA10C3F808DEEBD3A1C49DB9EB02DEEC167B1`. `git diff --cached --raw` was empty both times. RUSTFLAGS and CARGO_TARGET_DIR remained unset; all outputs used shared `backend/target`. Existing unrelated plan/notepad/UI artifacts were left alone. No implementation blocker remains for this bounded increment; diagnostics and final parent/reviewer gates remain explicitly outstanding.
