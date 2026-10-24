# Task20b2a Verification Surface

2026-10-24, MAIN workspace. Bounded completion of the recovered verification surface only, not Task20 completion or independent approval. No production logic, dependencies, manifest, wire acceptance, service preparation, engine, runtime, UI, staging or commits changed by this worker. Existing WIP preserved; the other formatter's 13 paths were not edited.

## Owned Paths

- `backend/tests/room_settings_updates.rs`: retain the 15-second settling assertion, await the existing settlement receiver before capturing settling, retain then drop its trusted request without acknowledging any fictional DB commit. Resume virtual time, abort/join actor and close auth/DB before the final settling/cancellation assertions. New blinds are 25/50 rather than the old 10/20; expected started stacks are 3950/3975 from grants of 4000.
- `backend/examples/room_settings_actor_consumer.rs`: standalone authenticated real WS subscription and owned resource lifecycle, reusing `tests/support/rooms.rs`, `tests/support/database.rs` and `examples/support/admin_socket.rs`.
- `backend/examples/support/settings_scenario.rs`: public handle replacement and observation scenario. Separate from lifecycle ownership to keep both modules below 250 pure LOC.
- This evidence note.

Read actual prepared_settings, actor_settings, mailbox_settings, commands, actor_state, the primary integration test, all three settings support modules, settings/DTOs, existing fixtures/consumers/socket helper, task20b-design and resume-20261023 scenario contract before implementation. No applicable AGENTS.md found. No read-only Git command was needed; the starting HEAD was provided by the parent, not independently reverified here.

## Reproduction And Focused Gates

- BEFORE: `rtk cargo test --locked --manifest-path backend/Cargo.toml --test room_settings_updates` reproduced `FAILED. 7 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.02s`. Failure was the immediate settling assertion at original line 72. Its panic also produced the existing temporary DB cleanup error (Windows os error 32); the new synchronized successful runs emitted no cleanup failure. RTK recall: `3eb5ba3b7f14`.
- AFTER: same unfiltered command passed all 8 cases in 1.02s after the fix; final formatted-source rerun passed 8 cases in 1.04s with explicit `exit=0`.
- `rtk cargo test --locked --manifest-path backend/Cargo.toml --lib ws::actor_tests`: exit 0, 7 passed, 51 filtered out, 1.12s. This is explicitly an internal filtered gate, not the integration-suite evidence.
- `rtk cargo test --locked --manifest-path backend/Cargo.toml --test room_settings_updates --test room_admin --test room_actor --test room_admission --test lobby_api --test runtime_rooms`: exit 0, 57 passed across 6 suites, 18.27s.
- `rtk cargo check --locked --manifest-path backend/Cargo.toml --example room_settings_actor_consumer`: final exit 0, dev-profile check finished in 0.81s. An initial missing `Result` annotation for socket cleanup was fixed before the first successful run.
- `rtk proxy rustfmt --edition 2024 --check --config skip_children=true "backend/examples/room_settings_actor_consumer.rs" "backend/examples/support/settings_scenario.rs" "backend/tests/room_settings_updates.rs"`: exit 0. Rustfmt stdout was used only as a formatting preview; all source changes were applied with apply_patch. Children were not formatted.
- `rtk cargo clippy --locked --manifest-path backend/Cargo.toml --example room_settings_actor_consumer --test room_settings_updates -- -D warnings`: FAILED in the out-of-scope existing `src/ws/prepared_settings.rs:7` on `clippy::too_long_first_doc_paragraph` (missing paragraph separation). Left untouched for its assigned owner/parent; no lint suppression or clean-Clippy claim.
- Diagnostics requested repeatedly on every owned Rust path: all timed out (daemon 30000ms or MCP request timeout). Native LSP is unverified, not clean.

## Real Consumer

Final command, after the module split and final typecheck:

```text
rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_settings_actor_consumer
```

Exit 0, compiled and ran the final example. Literal output:

```text
cleanup: socket closed=true, server joined cancelled=true, actor joined cancelled=true, seat released=true, auth stopped and DB pool closed=true; temporary fixture dropped
public ActorHandle settings replacement: authenticated WS settings/grant/admin/phase and public lobby agree; denied edit unchanged; new admission, 15s deadline and 25/50 blind debits verified; wire UpdateSettings remains disabled
exit=0
```

The consumer uses the public ActorHandle to preflight/replace an automatic configuration, not wire UpdateSettings or RoomService.update_settings. The trusted candidate factory invokes only the existing synchronous NlheGame::new without a custom lease or DP preparation. It observes the ordinary RoomUpdated DTO on a real authenticated, CSRF-established room subscription: new name/capacity/stack/blinds/timer, unchanged admin identity/index and Waiting phase, exact replacement grant/inventory/circulating total. A separate unseated authenticated observer captures readonly public lobby settings/phase through the existing registry API, not HTTP or live-lobby WS; no claim of those additional surfaces is made.

It rejects an explicit out-of-bounds buy-in, admits a second seat at the new default 4000, denies that non-admin's settings edit, compares unchanged actor view/revision/turn/settings, then consumes the next WS update as the real hand-start event. Thus an erroneous denial publication also disrupts the expected observation sequence. Start checks the new authoritative monotonic 15-second deadline bracket, projected WS deadline and new 25/50 blind debits, plus the public Preflop lobby phase. No outcome is acknowledged, no fake DB commit is made.

Scenario failures return errors instead of adding intentional assertion panics. A bounded scenario runs before unconditional socket/server/actor/auth/DB cleanup; errors are propagated after teardown. The existing reused socket helper's hello assertion is unchanged. Successful final runs leave no owned socket/server/actor/auth/DB resources running. Temporary fixture destruction uses the existing helper's Drop implementation; no manual filesystem deletion or process cleanup was needed on the successful path.

## Architectural Check And Limits

Pure LOC measured with content counts excluding blank/comment lines: primary test 125, lifecycle example 136, scenario helper 171. Responsibilities are regression scenario, consumer lifecycle, and consumer observations respectively. Typed settings parsing and typed ServerMessage decoding retain the existing boundaries. No unsafe, casts, unwrap/expect, new dependencies, domain escape hatches, added parameter bloat, logging changes or production fallback layers. Shared helpers are reused; the scenario helper's candidate/update functions each have multiple calls. Existing phase/messaging projection contracts are unchanged.

The timing regression was observed failing before and passing after the event barrier; changed blinds are distinguishable from the old values. No full backend/frontend gate was run, per the two-writer integration constraint. Production custom settings preparation remains Task20b2b; wire controls, membership/transfer/close and durable settlement remain deferred. Parent integration must resolve the existing Clippy doc issue and retain the explicit LSP limitation.
