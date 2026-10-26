# Task20c2 Intentional Close Evidence

## Current Verified Candidate

Final independent durable gate **APPROVE/HIGH, no remaining findings**: `task20c2-gate-final.md`, deep-high replacement reviewer `ses_e8a35c271ffeZrdyt81j9Staqr`. Earlier actual Oracle design/audits and inaccessible continuations are preserved in `task20c2-review.md`; this is not a fabricated final Oracle approval. Exact frozen candidate is32Rustpaths(19tracked+13new), base`6a7e3319aa624cc997752accbea8aae97ca30781`. Parent read every path and final correction. Local atomic landing is separate; no push or full Task20 completion.

Product landed in three new exact-path commits: `6e577bf73d2ab1690221ea17d1813173d231b797` (core/direct tests27), `59bc8fb6e1c5f07044bacbc0a6ae1dc816761ab4` (wire integration4), `bbc4342911775d2b4babf8054d1c3062e7e13f98` (consumer1). Parent independently checked the actual log, clean backend/frontend/e2e status and all13canonicalnewRustpaths tracked. All32sourcehashes/index/config preserved by the committer; receipt `task20c2-product-landing.md`. Evidence-only commit follows; no push or configuration change. This closes C2 only, not parent20.

- Final actual QA:85focused/2suites,444backend/61suites,239frontend/10files,alltargetClippy/fmt/build,frontendlint/typecheck/build,twomorefive-casewireinvocations and five-scenario standaloneconsumer allpass. `task20c2-final-qa.md` records exact commands, actual exits, owned teardown and all32hashes before/after.
- Gate independently ran5realwirecases+1exactnativeTurn/timeout+1exactpre-drainrebind and consumer5,allpass;32/32sourcehashes unchanged,index/config/HEAD unchanged,noQAresourcesleft.
- Publication P1: genuine two-principal RED before four-line post-dispatch fix; ACK now precedes one new deferred intent update, B acts only from delivered N+1 context. Immediate ACK->terminal remains unchanged. Exact fixture identity commits result before shared-revision HandCompleted->RoomClosed. Proof/withdrawn overstrict-clock attempt and successful settled proof are in progress-fix/progress-complete notes.
- Deadline proof retains exact authoritative Turn/Instant and timeout. Wire identity/phase/legal actions remain exact and checked remaining time cannot increase; no arbitrary tolerance, clock redesign, guard or schema change.
- Gate's test-observation P1 corrected by moving unchanged member-absence checks after matching terminal; only close_progress.rs hash changed to`2BD90C91264FD13E2F5A0100914C697F2F4D75D5EEB4AEA86BA65C1455BCB9A9`,other31hashes unchanged. Full QA reran on that final hash.
- Native/existing-wire Close, bounded inbox/drain, authority-free tombstone, fatal/auth fail-closed isolation and same-socket/new-binding FIFO are approved only for C2. Typed failure/resume and other wire controls remain Task20; full lifecycle remains21; actual DB durability/coordinator remains22. Consumer fixture acknowledgement is not a durable commit.
- Rust LSP requests timed out: UNVERIFIED,notclean; compiler/strictClippy/build/runtime evidence is the explicit fallback. No installs/toolconfiguration/target overrides or unrelated source changes.

## Historical Checkpoint

## Intermediate Checkpoint (Not Approval)

MAIN only, starting HEAD `6a7e3319aa624cc997752accbea8aae97ca30781`. Product tree initially clean; unrelated untracked planning artifacts preserved. Read the actual fresh terminal decision in task20c-architecture.md (not the inconclusive original consultation), task20c2 contract, C4/C6/C7/C8, current actor/delivery/runtime/auth paths and related tests. No schema, manifest, dependency, engine-algorithm or configuration change.

- Baseline: `rtk cargo test --locked --manifest-path backend/Cargo.toml --lib --test room_admin --test room_actor --test room_departure --test ws_security --test lobby_live --test lobby_api --test lobby_wire`: exit 0, 132 tests / 8 suites / 62.34s. Previous parent full baseline is 423 tests, not independently rerun yet.
- RED: `rtk cargo test --locked --manifest-path backend/Cargo.toml --test room_close`: exit 101, 0 passed / 2 failed; actual authenticated subscribed and non-subscribed Close both received IllegalAction rather than CommandResult. Error-path socket/server/runtime/auth/DB cleanup completed before propagation. RTK recall `10e4bcaf7a10`.
- First GREEN: `rtk cargo test --locked --manifest-path backend/Cargo.toml --test room_close --lib`: exit 0, 66 tests / 2 suites / 4.66s.
- Expanded GREEN: same command: exit 0, 80 tests / 2 suites / 6.06s. Includes four real WS scenarios and new internal drain/binding/fatal/overflow cases. Two intermediate compile failures were test-only CommandId wrapper construction mistakes, corrected to the checked domain wrapper.
- Changed-path LSP requests all timed out (30-second daemon/MCP timeouts). UNVERIFIED, not clean; compiler evidence is separate.

Implementation currently includes an accepted-revision plus one weak-requester intent, explicit completed-finalization flag, authority-free IntentionalClosed marker, synchronous receiver close/drain, and Active/Closing/Unbound bindings. Pending close permits actions/timeouts/read/subscription, rejects controls/settings/admission/departure, and retains the exact frozen-outcome receipt path. No retry policy or durability claim.

Lock order: Delivery pending lock may acquire the room owner lock solely for binding validity; no owner path acquires Delivery pending while retaining owner. Finalizer marks bindings without owner held, publishes owner marker under owner alone, releases owner, clears actual members, then atomically enqueues terminal and retires each binding under its pending lock. No guard crosses await/network/projection/registry/runtime work. Unknown non-subscribed deliveries validate the tombstone lazily, without history or implicit subscription. Queue capacity and byte limits remain unchanged.

Remaining at this checkpoint: run added auth/timeout cases, run real consumer, strict all-target Clippy, formatting, full locked suite/build, frontend regression gates, final size audit, and finish this note with exact final path list/results. Source is a partial implementation checkpoint, not a completed gate or Task20 approval.
