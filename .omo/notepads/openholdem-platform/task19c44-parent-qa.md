# Task19c And Task44 Parent QA

Scope: final combined solver/renewal working tree in MAIN, before implementation commits. This is not parent19/API/lobby completion or release approval. Original worker receipts remain in task19c-resumed.md and task44-resumed.md.

## Parent Delta

- Changed only tests/ws_idle/blocked.rs: use Harness::new() and its OS-assigned port instead of a fixed43121 listener. Renamed the driver to blocked::public_http_and_private_registered_socket_clock_proof; log the actual address. No production behavior or assertions weakened.
- Actual final driver bound127.0.0.1:56528. It independently exercised real TCP HTTP/WS plus SQLite, then closed its socket/server/actor/auth owner/pool and temporary fixture. No standalone server remains.
- LSP diagnostics on the changed driver timed out after30000ms. Worker attempts on all owned Rust files also timed out; native compiler/Clippy are the explicit fallback, not a clean-LSP claim.

## QA Matrix

| Scenario | Exact command from MAIN | Observed | Verdict | Artifact |
| --- | --- | --- | --- | --- |
| Complete combined backend regression | cargo test --locked --manifest-path backend/Cargo.toml |325 Rust tests plus7 doctests passed,0failed/ignored; final source after port fix. Native exit0; parsed TOTAL_PASSED_INCLUDING_DOCTESTS=332. | PASS | This receipt and native tool transcript; worker focused coverage in task19c-resumed.md/task44-resumed.md |
| Custom solver actual actor/value path and capacity edges | cargo test --locked --manifest-path backend/Cargo.toml --test custom_solver_actor --test solver_leases -- --nocapture |7passed. Initial counts[0,0,500], blinds[0,2,496]/[0,0,495], overpay[2,2,493], committed[0,0,505]/[0,0,495], value4000; resident9to8 after actor drop. Six residency/reuse/churn cases pass. | PASS | This receipt; task19c-resumed.md |
| Real HTTP/WS completed BUSY timeout/recovery | cargo test --locked --manifest-path backend/Cargo.toml --test ws_idle blocked::public_http_and_private_registered_socket_clock_proof -- --exact --nocapture |1passed/19filtered; HTTP200 bootstrap, WS101; busy_timeout5000ms, actual completion5589ms, fence/original/guest valid; unchanged metadata1000000/1043200/1604800. Snapshots<1s while lock still held; second failure unchanged; new activity after rollback renews1000100/1043300/1604800. | PASS | This receipt; task44-resumed.md retained broader expiry/fatal/mutation controls |
| Final formatting | cargo fmt --manifest-path backend/Cargo.toml --all -- --check | Native exit0 after port fix. | PASS | This receipt |
| Final all-target warning-denied Clippy | cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets -- -D warnings | Native exit0 after port fix. | PASS | This receipt |
| Actual server/library build | cargo build --locked --manifest-path backend/Cargo.toml | Native exit0, normal shared lean dev profile. | PASS | This receipt |

## Limits And Context

- Landed functional commits:23e2e89 pool/service with direct tests;884d84e NLHE constructor/fixture/test handoff;a3479cf auth maintenance classification/tests;963629a bounded WS renewal/idle regressions. Ownership documentation landed separately atbe7a7b6. All commits are local in MAIN, without unrelated files or history rewrites.

- All source/build/review work stays in MAIN. No worktree, global flag override, dependency upgrade, Git history rewrite or broad cleanup. Root profiles were committed separately atfe7afe1; source tests use the shared backend/target.
- The first full native run also passed325+7 before the test-only port fix; a second full run verified final source and computed the total from actual test result lines. PowerShell stderr redirection rendered Cargo progress as NativeCommandError records in that second transcript, but Cargo native exit was0 and every result passed. This is shell presentation, not a hidden failed gate.
- Actor proof uses a trusted settlement receipt; actual durable actor/database integration remains task22. No full136-table maximum-memory allocation or100-player capacity claim.
- Task19c/44 source inventories and historical red/green/manual evidence are in their worker receipts. Independent Oracle gate subsequently APPROVED; see task19c44-audit.md. Parent also ran the existing frontend239tests plus lint/typecheck/build, all passing, with no UI completion claim.
