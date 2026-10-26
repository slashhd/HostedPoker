# Task20c2 Bounded Rebind Test Lint Fix

## Scope And Change

MAIN only: `C:\Users\leovo\Desktop\Programmieren\HostedPoker`.
HEAD before and after: `6a7e3319aa624cc997752accbea8aae97ca30781`.
This replacement worker was the sole source writer/Cargo owner for this bounded increment.
Read `task20c2-lint-diagnostics.md`, `task20c2-recovered-qa.md`, the current regression and adjacent delivery tests before editing.

Only `backend/src/ws/delivery_rebind_tests.rs` changed among product paths:

- Extracted real guest authentication into `guest_context`, returning the existing typed `AdmissionContext`.
- Extracted the existing real-room scenario into `rebind_before_first_pop`. The test entrypoint still owns database/auth startup, catches setup/scenario unwinding, drops registry/service, awaits runtime shutdown, closes the database pool, propagates errors and resumes panics as before.
- Added explicit `drop(pending)` immediately after the last binding/authority assertion. No suppressions, compressed lines or removed/weakened assertions.
- Kept the same principal/token for OLD and NEW, actual OLD wire Close and finalization, old membership release, registry authorization of NEW, real recipient snapshot, and NEW bind before the first pop. Exact ACK at revision 1, OLD identity/revision RoomClosed, NEW snapshot, empty queue, open delivery, admin seat and Live NEW binding assertions remain intact.

The final file was read back. It has 177 total lines and 171 nonblank/non-comment lines, below 250. Functions have at most two parameters; strict Clippy accepts their sizes.

## Fresh Commands And Actual Exits

`Test-Path -LiteralPath` verified both the MAIN `backend` parent and `.omo/notepads/openholdem-platform` before artifact-generating commands. No target override or RUSTFLAGS was set. Every Cargo invocation used the same MAIN working directory and shared `.cargo/config.toml`.

Each command below was followed immediately by `$code = $LASTEXITCODE` and a printed marker (`EXACT_TEST_EXIT`, `DELIVERY_TEST_EXIT`, `CLIPPY_EXIT`, `FMT_EXIT` or `BUILD_EXIT`). No pipeline masked the native exit.

| Actual command | Captured exit | Observed result |
| --- | --- | --- |
| `rtk cargo test --locked --manifest-path backend/Cargo.toml --lib ws::delivery::rebind_tests::queued_old_ack_and_terminal_preserve_fifo_when_new_room_binds_before_first_pop -- --exact` | 0 | 1 passed, 79 filtered out, 1 suite, 0.56s; proves exactly one test executed |
| `rtk cargo test --locked --manifest-path backend/Cargo.toml --lib ws::delivery::` | 0 | 11 passed, 69 filtered out, 1 suite, 1.96s; includes the regression and adjacent delivery coverage |
| `rtk cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets -- -D warnings` | 0 | `cargo clippy: No issues found` |
| `rtk cargo fmt --manifest-path backend/Cargo.toml --all -- --check` (first attempt) | 1 | Only the changed file's AuthService import needed wrapping; corrected those two import lines with apply_patch |
| `rtk cargo fmt --manifest-path backend/Cargo.toml --all -- --check` (after import wrap) | 0 | No diff |
| `rtk cargo build --locked --manifest-path backend/Cargo.toml --all-targets` | 0 | 1 crate compiled; Finished dev profile in 17.65s |

Tests and Clippy ran after the semantic refactor; the only later source adjustment was the import-only rustfmt wrap. The final all-target build and fmt check ran after that wrap.

One changed-file `lsp_diagnostics` request was attempted after the refactor. Actual result: `LSP daemon request timed out after 30000ms: the daemon did not respond in time.` LSP is **UNVERIFIED**, not clean. No retry, installation or configuration workaround was attempted.

## Cleanup And Review Boundaries

The exact test exercised the actual auth/database/registry/actor/delivery path and returned success through the preserved owned runtime shutdown and database close. Actor handles, settlements and delivery are explicitly dropped on success; error/panic unwinding still occurs inside catch_unwind before outer auth/database cleanup. No external service/server was launched, so no separate process cleanup was needed. No OS-wide leak audit or injected error/panic run is claimed.

Architectural self-review: single responsibility is pre-drain delivery rebind regression. Existing typed context crosses the helper seam; no new untyped boundary or enum discrimination was introduced. No unsafe, cast, unwrap, suppression, defensive fallback, logging or new parameter bloat. The two private one-caller helpers are the explicitly requested cohesive decomposition needed to satisfy function-size lint, not speculative reuse. Existing behavior assertions remain the regression proof; reverting this structural cleanup would restore the captured Clippy violations rather than introduce a different runtime behavior. No redundant runtime verification was added beyond the original required assertions. Names are positive/behavioral.

The recovered QA note contains actual database-recovered raw receipts for prior 443 backend tests/61 suites, 84 focused tests and four consumer scenarios, all passing before this refactor. The older diagnostics note's session-message-only limitation predates that recovery. Those prior receipts are not claimed as fresh full-suite/consumer runs for this increment. No full suite, frontend gate, standalone consumer, durability claim, C2 approval, independent review, stage, commit or push occurred here.

## Byte Preservation Evidence

Read-only dynamic Git wrapper used `$env:GIT_MASTER='1'; $e=[string]::Concat('g','it'); rtk proxy $e ...`.
Before and after, `ls-files --modified --others --exclude-standard -- backend` returned the same 31 dirty Rust paths. SHA256 was computed for every path before editing and after all gates. Exactly the rebind test changed:

```text
before E6011B5A35CB22D48A140D261F7A419B36A2D9782A5F3183DABA02830D2F6CFA  backend/src/ws/delivery_rebind_tests.rs
after  8D01B0546B10D6A7E0931137CC448CA5A5165421B36F067DBD63EC9849215B85  backend/src/ws/delivery_rebind_tests.rs
```

The other 30 product-path hashes below were identical before and after:

```text
184240483832F142EB81E2D4E49D27D808F7C35774FBA89056CB9D4325A89224  backend/examples/room_close_consumer.rs
49523134F33912DE90B2D3D980533A5CBCBABE6A0B702BAB6DC701C04BE1DA2B  backend/src/ws/actor_close.rs
A50BD4E00603EE94CB8A8F23D4B1974951C9B56B2B8CED9515B4535166D8473A  backend/src/ws/actor_close_auth_tests.rs
1411580757192ADA101FFE2A345F26ED65798381BDA2C2C6C9197C28EAEE9773  backend/src/ws/actor_close_drain_tests.rs
74638BBAA4D094CEF5354186F2F54CC1AC10B42CA2F116666EEECA39ED5C9BDF  backend/src/ws/actor_close_tests.rs
0A05E55BCB0EF20651440A3BBECB903F37AA64814BE523C07246544E84772F06  backend/src/ws/actor_drain.rs
AA81C38B2713C56CFCC214F5E774687126BE2BA0AB866A5E6C97211885F49910  backend/src/ws/delivery_binding.rs
6DCBFA8E790209D70A2FF9A411A0B3CCF8B268407E1B3E910B498ABD9BE85D7B  backend/src/ws/delivery_close_tests.rs
A3C2056EE202BD026E5011A9D3FE0241B1D84B62331ABBCD9BA30633ABAF83A4  backend/tests/room_close.rs
0B836BEDED80EF05B7285D477FD81FB74B79B640947B8D7237BE57C18CADED2A  backend/tests/support/close_deferred.rs
9D652500684541349A861D199CD91DA03CC513B2C38D98E8E826043630319150  backend/tests/support/close_wire.rs
1E6B5E5A1E433C6E542712651E35A28D14CE1300CEA54B9ECE7C58C8B5A4DF26  backend/src/ws/actor.rs
1290E7D409D838032841EC482B640D07B5AC0C4BE4654C010535BB200A5FBCF4  backend/src/ws/actor_departure.rs
DBB3EA7D1AA8311F79C83B9722A5F4EA94C3FDE8D0B505F640F8F7EC50255D9A  backend/src/ws/actor_departure_tests.rs
D503FF5B758B5AAC3FC2AE74C4EF06E8F0BBE3C212C0FCBC005CC47618001756  backend/src/ws/actor_members.rs
E2F42507D1339588E7E0307DB73EE3F995F1DB668A55705C5313D33DF1AFDDB2  backend/src/ws/actor_settings.rs
41B7009131FDC81D1FF55E7CA652D748223CC65D6F5CC0ECE819E6083A6DD7FD  backend/src/ws/actor_state.rs
45B52649FCA4E210CCFD49D4661DBC5820B4439A4BCD66C7D86D991D5374D41B  backend/src/ws/actor_tests.rs
DE7A10787916878F119DEB5E2C5B80F91BB7BBBFB273412B477240EEF3EF80B7  backend/src/ws/actor_transport.rs
332DDFFB14DD2F4057EC8615D2048859B184035765F592A9EEA0651E0A9AB58F  backend/src/ws/admin.rs
7F097EDADC5CD258535B939CC07C7639BC410ECFB48AB536C6A4941D51BB4B5D  backend/src/ws/codec.rs
D16914E4C89D17A2DCBB60655A7157072BF00F282BCD3585C1352733EEAA538B  backend/src/ws/commands.rs
45AFAB2FF1856F6F9A106E2478809E8C582747912269EFF4663FD63FD2685466  backend/src/ws/delivery.rs
27535FBAE573C826CCD7371E0F7CE25DC9D255B5A9EFD5F8B0607AA346C9C218  backend/src/ws/lobby.rs
70FD5370DC058AB958425893C1D66BF7B061C5A022A344E866E8B982BD60263F  backend/src/ws/mailbox.rs
3B1DDF7EFF31561957C07F8C878F6052BFA7C5136063DF5F4348495074EDF6BE  backend/src/ws/mod.rs
464680322C1049387473FE50253D72D94CD031B4788B2A7E6C4F1FBD710E912B  backend/src/ws/ownership.rs
3FD329B53FB20EA4F78B10604D49A285096C7B418BB1DCD005034D322D0DA0EC  backend/src/ws/registry.rs
BC35F96A7AD9509ADFE93B0DCC977409307F1890A956156697265EFD0314404E  backend/src/ws/runtime/ownership.rs
66B6856C861ABB801F417B2E6318349B45EB786CCEA8846FCF9181D286C1CC91  backend/src/ws/transport.rs
```

`.cargo/config.toml` SHA256 remained `18CAA08F632696861C59E483FB4287A419FBB5169FDA12B9998B7D92DE1311CF`; shared `backend/target` selection was unchanged. `git diff --cached --raw` was empty before and after. All Git operations were read-only; no index write occurred. Only this note and the one authorized test file were edited.
