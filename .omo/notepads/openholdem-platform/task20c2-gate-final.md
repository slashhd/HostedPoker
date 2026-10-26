# Task20c2 Independent Final Gate

Current status: **FINAL APPROVE / HIGH confidence** for the exact frozen Task20c2 candidate. No remaining findings. Issued only after the completed source audit, four own executable checks and final preservation comparison below. Earlier pending statements are chronological phase receipts, not the current status.

Reviewer: category deep-high independent gate replacement, not an Oracle continuation. This is the sole active review lane; no additional reviewers will be delegated. Persisted prior Oracle findings are inputs, not final approval.

Scope: frozen Task20c2 source in the main HostedPoker worktree at expected HEAD `6a7e331`. Only this gate artifact may be edited. Product, tests, configuration, dependencies, index, and Git history must remain unchanged. LSP is explicitly UNVERIFIED and will not be invoked.

Planned phases: independently inventory and fingerprint the 32 candidate paths; inspect the current contract, QA evidence, core implementation and direct tests; execute the four required focused commands serially; compare final source/HEAD/index fingerprints; record findings and a final verdict only after completion.

## Phase Receipts

- Artifact parent verified to exist before this artifact was created.
- Required source audit and executable checks have not yet completed.

## Phase 1: Independent Freeze And Evidence Intake

Read the complete current 220-line final-QA artifact, including Post-Correction Final Freeze And Receipt (COMPLETED PASS), the intentional-close contract, fresh architecture decision, original P1/deadline decision/replacement static finding in review.md, completed publication correction, and recommended R1/R2/R3 decomposition. Historical INPROGRESS and WITHHOLD sections remain historical, not the current QA result or an inherited approval.

Own read-only Git discovery through the required dynamic RTK wrapper returned 19 tracked modified backend Rust paths plus 13 new backend Rust paths, exactly 32; no frontend/e2e product changes. HEAD is `6a7e3319aa624cc997752accbea8aae97ca30781`; cached raw diff is empty. Own SHA256 readings match every entry of the post-correction QA freeze (the original table with only close_progress.rs substituted). Index SHA256 is `016439D626A4F56C59364DE5155EA10C3F808DEEBD3A1C49DB9EB02DEEC167B1`; .cargo/config.toml SHA256 is `18CAA08F632696861C59E483FB4287A419FBB5169FDA12B9998B7D92DE1311CF`. RUSTFLAGS and CARGO_TARGET_DIR are unset. No alternate target/configuration was introduced.

Actual initial source fingerprints:

```text
87BE34D43F9F9D510CA15F5177397BBB84B87578241B2E0680F006E84E2AAF69 backend/examples/room_close_consumer.rs
08E3F9CE212127C0385578D53E02316A85C2F64A524D077EF8C1A8DCB74999F4 backend/src/ws/actor.rs
49523134F33912DE90B2D3D980533A5CBCBABE6A0B702BAB6DC701C04BE1DA2B backend/src/ws/actor_close.rs
A50BD4E00603EE94CB8A8F23D4B1974951C9B56B2B8CED9515B4535166D8473A backend/src/ws/actor_close_auth_tests.rs
1411580757192ADA101FFE2A345F26ED65798381BDA2C2C6C9197C28EAEE9773 backend/src/ws/actor_close_drain_tests.rs
74638BBAA4D094CEF5354186F2F54CC1AC10B42CA2F116666EEECA39ED5C9BDF backend/src/ws/actor_close_tests.rs
1290E7D409D838032841EC482B640D07B5AC0C4BE4654C010535BB200A5FBCF4 backend/src/ws/actor_departure.rs
DBB3EA7D1AA8311F79C83B9722A5F4EA94C3FDE8D0B505F640F8F7EC50255D9A backend/src/ws/actor_departure_tests.rs
0A05E55BCB0EF20651440A3BBECB903F37AA64814BE523C07246544E84772F06 backend/src/ws/actor_drain.rs
D503FF5B758B5AAC3FC2AE74C4EF06E8F0BBE3C212C0FCBC005CC47618001756 backend/src/ws/actor_members.rs
E2F42507D1339588E7E0307DB73EE3F995F1DB668A55705C5313D33DF1AFDDB2 backend/src/ws/actor_settings.rs
41B7009131FDC81D1FF55E7CA652D748223CC65D6F5CC0ECE819E6083A6DD7FD backend/src/ws/actor_state.rs
45B52649FCA4E210CCFD49D4661DBC5820B4439A4BCD66C7D86D991D5374D41B backend/src/ws/actor_tests.rs
DE7A10787916878F119DEB5E2C5B80F91BB7BBBFB273412B477240EEF3EF80B7 backend/src/ws/actor_transport.rs
332DDFFB14DD2F4057EC8615D2048859B184035765F592A9EEA0651E0A9AB58F backend/src/ws/admin.rs
7F097EDADC5CD258535B939CC07C7639BC410ECFB48AB536C6A4941D51BB4B5D backend/src/ws/codec.rs
D16914E4C89D17A2DCBB60655A7157072BF00F282BCD3585C1352733EEAA538B backend/src/ws/commands.rs
45AFAB2FF1856F6F9A106E2478809E8C582747912269EFF4663FD63FD2685466 backend/src/ws/delivery.rs
AA81C38B2713C56CFCC214F5E774687126BE2BA0AB866A5E6C97211885F49910 backend/src/ws/delivery_binding.rs
6DCBFA8E790209D70A2FF9A411A0B3CCF8B268407E1B3E910B498ABD9BE85D7B backend/src/ws/delivery_close_tests.rs
8D01B0546B10D6A7E0931137CC448CA5A5165421B36F067DBD63EC9849215B85 backend/src/ws/delivery_rebind_tests.rs
27535FBAE573C826CCD7371E0F7CE25DC9D255B5A9EFD5F8B0607AA346C9C218 backend/src/ws/lobby.rs
70FD5370DC058AB958425893C1D66BF7B061C5A022A344E866E8B982BD60263F backend/src/ws/mailbox.rs
3B1DDF7EFF31561957C07F8C878F6052BFA7C5136063DF5F4348495074EDF6BE backend/src/ws/mod.rs
464680322C1049387473FE50253D72D94CD031B4788B2A7E6C4F1FBD710E912B backend/src/ws/ownership.rs
3FD329B53FB20EA4F78B10604D49A285096C7B418BB1DCD005034D322D0DA0EC backend/src/ws/registry.rs
BC35F96A7AD9509ADFE93B0DCC977409307F1890A956156697265EFD0314404E backend/src/ws/runtime/ownership.rs
66B6856C861ABB801F417B2E6318349B45EB786CCEA8846FCF9181D286C1CC91 backend/src/ws/transport.rs
03385A3B101746E2C2DCA7EACC272BBFF82614822FF94EA3543B4BA1BEBFDF50 backend/tests/room_close.rs
7A3FCE42CC85B8A7CEA4E9E3AF38D74D9F8382B0D01BCA49DED875759A1CCEBD backend/tests/support/close_deferred.rs
2BD90C91264FD13E2F5A0100914C697F2F4D75D5EEB4AEA86BA65C1455BCB9A9 backend/tests/support/close_progress.rs
9D652500684541349A861D199CD91DA03CC513B2C38D98E8E826043630319150 backend/tests/support/close_wire.rs
```

Inspection-tool limitation: optional `rtk rg --files ...` could not spawn rg (absent from PATH). Switched to specialized Glob/Read, without installation or claiming a successful rg run. No AGENTS.md was found in the workspace; root AGENTS.md is absent. This is not an executable product-check failure. Core audit is underway; no final approval yet.

## Phase 2: Own Source Audit Completed

Independently read all 32 candidate files in full, the actual tracked Git diff, and adjacent outbound/connection/projector/runtime/handle/session-seat lease and test resource-owner code. Specialized content search cross-checked the close producers, finalizer callers and tombstone consumers. No additional reviewer was used. The following are this reviewer's source conclusions, not a transcription of prior approval:

| Contract / risk | Actual source evidence and assessment |
| --- | --- |
| Authenticated close and bounded intent | actor_close.rs:22 authorizes current admin through admin.rs:21 and actor_state.rs:89, checks duplicate intent and checked_next before mutation. Only accepted revision and one weak requester are retained. mailbox.rs:44 checks room identity; codec.rs:100 resolves session-authorized membership. Public identifiers do not grant authority. |
| Deferred revision publication (original P1) | actor.rs:196 captures preexisting intent, dispatches first (actor_transport.rs:138 queues the ACK), finalizes immediate closure FIRST, and only then publishes StateChanged for a newly deferred intent. No repeated announcement on subsequent messages, no publication inside request_close, no implicit subscriber insertion. Immediate close returns before the ordinary-update branch. Resolved. |
| Actual phase, native deadline and wire context | request_close mutates only intent/revision; public_phase retains playing/settling. actor_state.rs:133 keeps the strict revision/hand/turn guard. actor_close_tests.rs:200 compares the entire Turn (including Instant/generation) and exercises its original timeout. close_progress.rs:196 checks exact room/incarnation/hand/phase/recipient (including legal actions)/turn/player, checked remaining durations and non-extension. nlhe_transport.rs:82 remains the existing separately sampled projection; no arbitrary tolerance or new clock anchor. |
| Real peer progress, no hidden refresh | close_progress.rs:80 creates distinct A/B principals; opening gives B the turn. After A's accepted N+1, B's next unsolicited StateChanged is checked and action(actor, &delivered, Fold) constructs context only from that received snapshot. No post-close snapshot, subscribe, Table::fold or native context refresh appears in this scenario. A's update is read after its ACK. Older deferred helpers retain their separate snapshot-availability purpose, not the proof of B's actionable revision. |
| Exact settlement before terminal | actor_state.rs:155 requires expected == received == current pending identity, prepares checked transition before commit, commits and publishes critical HandCompleted before dispatch returns. actor.rs then finalizes, at the same committed revision. Wrong/stale identity is a no-op; dropped receipt remains pending; active/current turn/pending outcome blocks finalization. Overflow occurs before commit, not fabricated completion. |
| Bounded accepted inbox and admission leases | actor.rs:114 creates the 256-slot inbox; actor_drain.rs:15 closes then try_recv-drains without await, exhaustively rejects native controls, departure, settings, snapshot, admission and summary; wire requests receive critical rejected CommandResults at final revision. Admission lease drops precede reply. mailbox.rs uses try_send, never reserved async permits; failed sends drop racing provisional requests. actor_close_drain_tests.rs exercises drained requests, unknown nonsubscriber ACK and both queued/racing seat release. |
| Release before terminal, authority-free marker | actor_close.rs:55 deduplicates at most 512 explicit subscribers plus one requester, drains, marks exact bindings Closing, transitions owner under its lock, releases the lock, clears actual member leases, then calls finish_close. ownership.rs:45 marker contains only Revision, no seats/port/engine/admin authority. RoomHandle holds session+room, not a seat lease. Therefore membership/fence release precedes any terminal enqueue; HandCompleted is deliberately an earlier observable event. |
| Terminal-observation race (replacement P1) | close_progress.rs:239 validates HandCompleted identity/result/revision; :248 receives and validates matching RoomClosed; :253 then runs the SAME seat-absence assertion loop. Current helper SHA256 is 2BD90C91264FD13E2F5A0100914C697F2F4D75D5EEB4AEA86BA65C1455BCB9A9. Its code matches the authorized block move in the QA delta, with no removed predicate or timing workaround. Other 31 hashes match the prior freeze. Resolved. |
| Completed intentional versus fatal/cancel/poison | actor.rs:210 skips shutdown only after close_completed, set after terminal processing. Otherwise requester/subscriber deliveries close and owner becomes Stopped. runtime/ownership.rs preserves only a clean intentional marker; poisoned owner becomes Stopped. finalize_close has no await/cancellation point. Binding authority rejects poisoned owner, Stopped and missing live membership; Delivery::is_open rechecks expiry/revocation even after unbinding. Relevant fatal/overflow/poison/expiry/revocation tests were read. |
| FIFO, pressure and healthy isolation | delivery.rs serializes Closing and atomic terminal enqueue/unbind under its pending mutex. Unknown active old bindings may drain preauthorized ACKs only on intentional retirement. outbound.rs retains 32-frame / 65,536-byte bounds; ACK/HandCompleted/RoomClosed remain critical, ordinary StateChanged alone coalesces. Recipient overflow/poison closes only that delivery; no queue-wide close, eviction, retry or spill is introduced. Existing mutex contention tests preserve healthy delivery. |
| Rebind before old first pop | delivery_rebind_tests.rs:102 uses real actor wire Close, finalizes and creates distinct NEW with the same principal, authorizes/binds NEW at :145 BEFORE the first pop at :155. Assertions require exact OLD ACK -> OLD terminal -> NEW snapshot and retained live NEW authority. delivery.rs bind does not clear/reorder queue. |
| Old room unavailable and socket reuse | ownership/codec/registry reject the terminal room; lobby.rs:91 reports Closed/zero until runtime retirement removes matching room/code. close_wire.rs drives native and wire old snapshot errors, bounded HTTP 404 join, same-socket lobby and NEW room subscription, reusable seat fence, native NEW close/logout. Subscribed and nonsubscribed immediate paths require ACK followed immediately by terminal. Deferred nonsubscriber receives no ordinary updates or HandCompleted. |
| Scope and commit boundaries | R1/R2/R3 account for exactly 27 core/direct-test + 4 integration + 1 consumer paths. Coalescing enum lifecycle consumers/direct tests avoids incomplete intermediate APIs; this review does not execute intermediate commits. The publication correction changes no clock/projector/DTO/schema/action guard/FIFO algorithm. New Message::Close/Operation::Close are the intended base C2 routing, not an extra correction. No persistence retry, UI, empty-room policy or Task21 implementation is introduced. |

No remaining source blocker found. Current full QA is independently attributed to task20c2-final-qa.md: post-correction 85 focused, 444 backend / 61 suites, two additional five-wire runs, consumer five, strict all-target Clippy/fmt/build, frontend 239 / 10 files plus lint/typecheck/build, stable final hashes. I have read and checked applicability of that evidence; I have NOT rerun those broad gates. Own required targeted checks are still pending, so status remains INPROGRESS, not APPROVE.

Before build execution, verified existing `backend` and `backend/target` parents. Sole Cargo ownership is supplied by the handoff and QA's explicit release; no background process or competing Cargo invocation has been started by this reviewer.

## Phase 3: Own Serial Executable Receipts

Each command captures `$code=$LASTEXITCODE`, prints its marker, and exits with that code. These are actual executions in this gate turn, not prior QA results. No tests are overlapped.

1. `rtk cargo test --locked --manifest-path backend/Cargo.toml --test room_close`

```text
cargo test: 5 passed (1 suite, 1.41s)
GATE_WIRE_EXIT=0
```

The unfiltered target contains exactly the five cases directly read in room_close.rs: subscribed immediate close; nonsubscribed immediate close; active deferred close; settling deferred close; two-principal legal wire action from unsolicited intent context. All five executed successfully. Native exact/rebind exact/consumer and final preservation are still pending; no final approval yet.

2. `rtk cargo test --locked --manifest-path backend/Cargo.toml --lib ws::actor_tests::close_tests::close_intent_preserves_turn_deadline_and_timeout_progress -- --exact`

```text
cargo test: 1 passed, 79 filtered out (1 suite, 0.43s)
GATE_NATIVE_EXACT_EXIT=0
```

Exactly one requested native case executed, not a zero-test filter. Whole authoritative Turn equality and original-timeout progression passed. Rebind/consumer/final preservation remain pending.

3. `rtk cargo test --locked --manifest-path backend/Cargo.toml --lib ws::delivery::rebind_tests::queued_old_ack_and_terminal_preserve_fifo_when_new_room_binds_before_first_pop -- --exact`

```text
cargo test: 1 passed, 79 filtered out (1 suite, 0.43s)
GATE_REBIND_EXACT_EXIT=0
```

Exactly one requested rebind-before-first-pop case executed. Total own focused cases so far: 5 + 1 + 1 = 7 passed. Consumer and final preservation remain pending, so this is still not approval.

4. `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_close_consumer`

Actual executable was `backend/target\debug\examples\room_close_consumer.exe`; existing dev profile finished in 0.40s. Literal output (all five scenario receipts and cleanup):

```text
authenticated Close: subscribed=true; ACK then RoomClosed; fence released; same socket lobby/new room; old room unavailable; native close/logout; sockets/server/runtime/auth/database cleaned
authenticated Close: subscribed=false; ACK then RoomClosed; fence released; same socket lobby/new room; old room unavailable; native close/logout; sockets/server/runtime/auth/database cleaned
authenticated deferred Close: pending=false; acceptance without terminal; exact fixture receipt only; HandCompleted before RoomClosed at same committed revision; all owned resources cleaned; no DB durability claim
authenticated deferred Close: pending=true; acceptance without terminal; exact fixture receipt only; HandCompleted before RoomClosed at same committed revision; all owned resources cleaned; no DB durability claim
A close ACK accepted at N+1; B waiting for unsolicited ordinary intent context
two-principal progress teardown: sockets/server/actor/runtime/auth/database cleaned
authenticated two-principal deferred Close: A ACK before intent update; B legal wire Fold accepted from delivered N+1 context; exact fixture receipt only; both HandCompleted before RoomClosed at same committed revision; membership gone before terminal; all owned resources cleaned; no DB durability claim
GATE_CONSUMER_EXIT=0
```

All four required commands returned exit 0, with seven actually executed focused cases and five actual consumer scenarios. The consumer's membership wording is interpreted with the audited terminal-first assertion boundary, not as a new HandCompleted barrier. All owned socket close/drop, server abort/join, actor completion/join, room runtime shutdown, auth shutdown and database close/drop paths returned; no detached task/server was launched by this reviewer. No QA resources remain from these completed commands. This is fixture-owner lifecycle evidence, not an OS-wide resource-leak audit. Final source/HEAD/index/config comparison remains pending before a verdict.

## Phase 4: Final Preservation

Repeated the same Git-derived inventory and SHA256 measurement after all four executable checks. Actual output: `FINAL_TRACKED=19 FINAL_NEW=13 FINAL_TOTAL=32`, `GATE_FINAL_PRESERVATION_EXIT=0`. Compared every final path/hash pair against Phase 1 and the current post-correction QA freeze: **32/32 match**, no added/removed product path. The complete Phase 1 table is also the final table. The helper remains `2BD90C91264FD13E2F5A0100914C697F2F4D75D5EEB4AEA86BA65C1455BCB9A9`; the other 31 match the QA artifact's original table exactly.

HEAD remains `6a7e3319aa624cc997752accbea8aae97ca30781`; cached raw diff remains empty; index SHA256 remains `016439D626A4F56C59364DE5155EA10C3F808DEEBD3A1C49DB9EB02DEEC167B1`; .cargo/config.toml SHA256 remains `18CAA08F632696861C59E483FB4287A419FBB5169FDA12B9998B7D92DE1311CF`. RUSTFLAGS and CARGO_TARGET_DIR remain unset. The existing configuration targets only backend/target, corroborated by the consumer executable path. No product/test/config/dependency/schema/format edits, installs, alternate cache/target, worktrees, stage/index/history edits, commit or push were performed. This gate artifact is the only file edited by this reviewer; generated outputs from required Cargo/test execution used existing owners and configured target.

## Own QA Matrix

Artifact for each row: `.omo/notepads/openholdem-platform/task20c2-gate-final.md`, Phase 3 command receipts and literal consumer transcript above. The named source cases were independently read, and unfiltered/exact executed counts establish that these are not zero-case successes.

| Scenario | Exact command/action | Expected and observed | Verdict | Artifact |
| --- | --- | --- | --- | --- |
| Subscribed immediate close | Phase 3 command 1, subscribed_close_preserves_terminal_and_releases_membership | ACK immediately followed by matching terminal; membership gone; same-socket lobby/new room and old-room rejection; passed | PASS | This artifact, Phase 3.1 (5-case target) and 3.4 receipt 1 |
| Nonsubscribed requester | Phase 3 command 1, nonsubscribed_close_preserves_ack_without_implicit_subscription | ACK then terminal, no implicit ordinary update; same-socket reuse; passed | PASS | This artifact, Phase 3.1 and 3.4 receipt 2 |
| Active deferred close | Phase 3 command 1, active_wire_close_waits_for_exact_completion_before_terminal | Active phase/context availability; exact fixture receipt required; HandCompleted before terminal at shared revision; passed | PASS | This artifact, Phase 3.1 and 3.4 receipt 3 |
| Already-settling close | Phase 3 command 1, settling_wire_close_waits_for_exact_completion_before_terminal | Settling preserved; duplicate/pause/resume rejected; no premature award/terminal; exact completion order; passed | PASS | This artifact, Phase 3.1 and 3.4 receipt 4 |
| Other principal's delivered-context action | Phase 3 command 1, deferred_close_publishes_context_for_other_principals_legal_wire_action | A ACK first; unsolicited N+1 to B; exact identity and non-extended remaining duration; legal Fold from delivered context; both completion/terminal sequences and terminal-observed seat absence; passed | PASS | This artifact, Phase 3.1 and 3.4 receipt 5 plus explicit teardown |
| Native monotonic deadline | Phase 3 command 2, exact native test | Whole Turn unchanged and original-deadline timeout progresses once; 1 passed, 79 filtered | PASS | This artifact, Phase 3.2 |
| New bind before old drain | Phase 3 command 3, exact rebind test | Same principal binds distinct new room before first pop; old ACK -> old terminal -> new snapshot FIFO, new authority live; 1 passed, 79 filtered | PASS | This artifact, Phase 3.3 |
| Executable consumer/resource owners | Phase 3 command 4 | All five real HTTP/WS/native scenarios finish; explicit resource cleanup; exit 0 | PASS | This artifact, Phase 3.4 literal transcript |

## Final Verdict

**APPROVE / HIGH confidence. No Remaining Findings.**

The frozen candidate satisfies the intentional-close contract. Both concrete prior P1 findings are resolved in the actual source and supported by this reviewer's own executed checks: deferred close publishes the actionable revision after acceptance without mutating the authoritative turn, and the progress proof observes the terminal before asserting member absence. Immediate/deferred lifecycle, exact-receipt completion order, bounded drain, authority removal, fail-closed exceptions and FIFO rebinding are consistent across the actor, delivery, registry and socket paths. Seven focused cases and all five consumer scenarios passed here; final source/HEAD/index/config preservation passed.

This is the definitive result of the **category deep-high independent gate replacement**, not an Oracle result, recovered continuation, concurrent panel or inferred approval from prior static passes. Prior Oracle decisions were authentic persisted inputs; their unrecoverable continuations remain unapproved history. This artifact was created INPROGRESS first, updated after actual phases, and finalized only after all own checks. Sole Cargo ownership is released back to the parent; no QA resources or background reviewer tasks remain.

### Limits And Non-Blocking Notes

- Approval applies only to the exact 32-path candidate and hashes recorded here, on this HEAD. Later source changes require reassessment. The complete broad backend/frontend/strict QA belongs to the independently completed post-correction QA receipt, whose current-source applicability was verified; it is not represented as rerun by this reviewer.
- Rust LSP remains **UNVERIFIED** due to the known timeout. No LSP invocation, clean-diagnostics claim or tool installation was made. Current compiler, strict all-target Clippy, fmt and build evidence is the explicit fallback, alongside this gate's real compilations and targeted execution.
- Exact authoritative Turn/Instant preservation plus checked, non-extended per-snapshot remaining time is the settled contract. Absolute UnixMillis equality is not required; existing presentation quantization is not authority mutation. No clock redesign or tolerance was introduced.
- Fixture acknowledgements prove identity/order, not DB persistence durability (Task22). No UI/browser acceptance, full Task20 or Task21 completion, persistence retry coordinator, automatic empty-room policy or OS-wide leak audit is claimed. The later typed failure-resume seam still must retry the identical frozen outcome without restarting play or cancelling close.
- Recommended R1/R2/R3 boundaries were read and their exact 27/4/1 accounting checked; intermediate commit states were not built. Parent retains responsibility for exact staging/evidence selection and any previously authorized commits. No commit was performed or general completion authorization inferred here.
- The progress helper's existing 249 pure-line warning band is a future additive-edit consideration, not a blocker or reason for an unrequested refactor. The optional rg availability issue was resolved by specialized source reads/search, not hidden or misreported as a passing command.
