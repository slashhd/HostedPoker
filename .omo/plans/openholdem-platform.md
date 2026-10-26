# openholdem-platform - Work Plan

## TL;DR (For humans)
<!-- Fill this LAST, after the detailed plan below is written, so it summarizes the REAL plan. -->
<!-- Plain English for a non-engineer: NO file paths, NO todo numbers, NO wave/agent/tool names. -->

**Who this is for and what changes for them:** Players get fair, private Texas Hold'em on desktop and mobile. Self-hosters can run multiple lobbies on their own server, while contributors get a documented engine they can extend.

**What you'll get:** Registered and guest play, live room discovery and administration, exact side pots and interactive chip betting, persistent lifetime statistics, single-command hosting, automated tests and release documentation. Capacity is verified for 100 simultaneously active players.

**Why this approach:** Each table has one authoritative owner for actions and clocks, while all tables share one database. A finished hand is saved atomically before winnings are finalized or another hand begins, so restarting during a later hand cannot erase earlier results or record incomplete wagers.

**What it will NOT do:** No real money, payments, chat, tutorials, bots, tournaments or distributed server cluster. Active tables do not resume after restart, custom starting chip counts use a fixed buy-in, and capacity above 100 players is not promised without another benchmark.

**Effort:** XL
<!-- Effort is exactly ONE band, never hours/days. Quick = single edit, minutes of agent work; Short = one focused change, a few files; Medium = multi-file feature in one session; Large = several waves, one long session; XL = multi-session or architectural work. A written duration is rewritten to a band. -->
**Risk:** High - poker edge cases, private-card boundaries and durable result ordering require exhaustive and real-surface verification.
**Decisions to sanity-check:** Your three choices are binding: one server/shared database, fixed custom buy-in, and ephemeral active games with durable completed-hand statistics. Documented safety limits bound custom chip optimization; a virtual bank preserves exact value. The native planning gap reviewer was unavailable; a read-only fallback audit and structural checks are recorded, not a high-accuracy approval. No legal license is selected for the owner.

Your next move: choose a separate implementation session or an optional high-accuracy plan review. Full execution detail follows below.

---

> TL;DR (machine): XL / High risk; 42 implementation tasks in 7 waves plus 4 final verifiers; Rust NLHE, secure multiplayer, exact chips, React client, atomic completed-hand stats, Docker/CI/docs and measured100-player release gates.

## Scope
### Affected user and ideal state
<!-- From the draft ledger: who this touches and how they use it, then one IS row per property with its reason, then one GAP row per difference with its reason. Every todo below closes a GAP row; ## Success criteria proves every IS row. -->
**Affected user:** Players need fair, private and responsive online play; self-hosters need predictable setup and durable accounts/statistics; contributors need an English, typed, modular codebase. There is no application today. Execution delivers the complete requested platform, not a reduced phase-one slice.

| Row | Statement | Reason |
| --- | --- | --- |
| IS-1 | Correct classic NLHE; unauthorized cards never leave the server | Fairness and confidentiality |
| GAP-1 | No engine, evaluator, settlement or private-state projection exists | Correctness/security require new foundations |
| IS-2 | Numeric and manual physical-chip wagers/change/awards conserve integer value | Visual interactions must not alter the economy |
| GAP-2 | No chip models, inventories or change solver exist | Arbitrary custom denominations need exact bounded algorithms |
| IS-3 | Guests and registered users can discover/create/join/administer rooms; registered stats are available | Both identity modes must complete the main user flow |
| GAP-3 | No identity, session, lobby, membership or REST layer exists | Public IDs cannot serve as credentials |
| IS-4 | Desktop and mobile users see all seats and can reliably submit legal actions | Ten-player and touch layouts must remain usable |
| GAP-4 | No client, assets, accessible controls or interaction state exists | Desktop-only and decorative chip implementations are insufficient |
| IS-5 | Commands, timers, disconnects and reconnects are authoritative and idempotent | Network failures must not mutate a hand twice |
| GAP-5 | No actors, bounded queues or WS synchronization exist | Concurrency must be resolved server-side |
| IS-6 | Completed-hand results/statistics survive restart; unfinished-hand wagers never contaminate them | Explicit user requirement protects earlier hands in the same lobby |
| GAP-6 | No database schema or durable completion boundary exists | Periodic/partial stats flushing would violate the request |
| IS-7 | A single server runs multiple rooms against one persistent DB and demonstrably supports 100 active players | Self-hostability and measured capacity |
| GAP-7 | No deployment, operational backup or load/crash verification exists | SQLite/container persistence is not automatic |
| IS-8 | English contracts/docs, extensible engine, comprehensive tests and CI make the repository maintainable | A clean public release needs reproducible quality |
| GAP-8 | No manifests, tooling, documentation or extension contract exists | Every convention must be established explicitly |

### Must have

- All five user phases, implemented through seven dependency-driven waves; no phase is omitted.
- One Rust backend process with independent Tokio room actors and ONE SQLx SQLite pool/path for users, sessions, completed hands/results and aggregates. A Vite React TypeScript SPA is served by a same-origin Caddy frontend container.
- Accepted target: 100 simultaneously active players, tested as 10x10-player rooms and 50x2-player rooms, sharing the same DB. Larger capacity is not a release claim.
- Axum 0.8.9, SQLx 0.9.0, ts-rs 12.0.1 as researched baselines; rand 0.9.2 plus compatible rand_chacha preserves the requested OsRng name. Lock exact compatible versions in Cargo.lock/package-lock.json and pinned toolchains at task 1. Resolve current frontend package releases from official docs at execution; do not guess package API compatibility. Require Rust >=1.88 for the selected ts-rs and verify all dependencies against the pinned toolchain.
- Registered/guest sessions, Argon2id, admission passwords, public discovery/code joining, administration, settings, stats, full NLHE, numeric/manual chip UI, timers/disconnects, accessible mobile/desktop layouts, automated QA, Docker/Compose, CI and English docs.

### Binding implementation contracts

The following numbered contracts are normative. Paths referenced in todos are NEW planned files unless marked as observed evidence; there is no existing product code to copy.

**C-1: repository and module boundary.** Keep backend/Cargo.toml, backend/migrations, backend/src/{api,auth,db,engine,protocol,ws}, backend/src/{lib,main}.rs and backend/tests. Keep frontend/src/{components,hooks,pages,stores,utils,types/generated}; root e2e/ is Playwright's testDir through frontend/playwright.config.ts. Add deploy/Caddyfile, backend/Dockerfile, frontend/Dockerfile, docker-compose.yml, docs/{architecture,rules,protocol,operations,extending}.md, README.md, and .github/workflows/ci.yml. Engine modules must not import Axum, SQLx, Tokio networking or frontend concerns. No serialization of a complete authoritative engine state. Test fixtures may inject clocks, entropy and persistence through constructors, never public production endpoints or seed configuration.

**C-2: types, limits and chip rules.** Use distinct PlayerId, UserId, RoomId, HandId, TurnId and CommandId UUID newtypes; public IDs are not credentials. ChipAmount is checked u64, constrained to SQLite signed-integer storage limits. Chip amounts, signed net results, counters and u64 revisions are decimal strings on the wire; frontend converts to bigint. Counts are bounded u32 numbers. No floats, saturating arithmetic, rounding or client-supplied balance authority. Internal safety defaults: buy-in <=100,000 units, room circulating value <=1,000,000, max 8 denominations, max 128 rooms and max 8 cached custom solver tables. These documented bounds keep exact custom optimization finite and can be increased only with solver/load re-verification; they are not an unlimited-value promise. Inventory totals always equal remaining stack. Denominations are unique positive integer values and include value 1 even if its initial count is zero. A virtual bank exchanges equal VALUE, not conserved denomination counts. Pots have numeric values and eligible IDs; their visual breakdown is synthetic and does not determine eligibility or amounts. No rake, fees, ante, straddle or persistent bankroll.

Automatic denomination candidates are [1,5,25,100,500,1000,5000,25000], truncated to values <=max(1,targetStartingStack/4); this divisibility chain admits optimal greedy minimum-count change. For a playable starting inventory, reserve up to 20 unit chips, then up to 10 chips of each remaining denomination <=BB using remaining budget in ascending order; distribute the remainder greedily. Target stack is room startingStack, or a player's selected automatic buy-in. Custom mode validates sum(value*count)==fixed buy-in and forces minBuyIn=maxBuyIn=startingStack; exact counts are preserved at admission. Build exact minimum-chip dynamic programming tables for custom sets up to the room circulating-value cap, off the async runtime with a bounded worker/semaphore; deterministic ties prefer larger denominations. Global bounded cache keyed by sorted values avoids rebuilding on every action. Manual payment selections must exist in the current inventory and cover the additional debit; overpayment returns exact change. Automatic amount mode may exchange/normalize the remaining inventory. Numeric-only rooms reject payment selections and do not require an inventory payload. Rendering caps/virtualizes chip glyphs without dropping underlying counts.

Task19 solver-ownership resolution: cache capacity8 means8 cache-owned immutable tables, not8 active custom configurations. Production custom actors retain opaque immutable zero-copy solver leases; ChangeTable stays non-Clone. One shared pool serves borrowing and lease APIs, with at most136 service-managed distinct resident/building custom tables (=128 room capacity+8 cache/preparation headroom), reserving before allocation and releasing only after backing destruction. At cap1M the accounted DP backing bound is544000544bytes, not an RSS promise. Evict cache references before allocation; a bounded weak index reuses live evicted entries without rebuilding. Residency/worker saturation returns typed transient Busy, no unbounded waiting, per-room table copies or permanent8-active-config limit. Build/scheduling permits stay in bounded service off-runtime; pure engine pool uses std ownership primitives only. Room creation/settings candidates acquire leases before actor construction/swap, dropping them on rejection/cancellation.

**C-3: game engine and poker house rules.** GameEngine is synchronous and actor-owned (Send); associated action/view/outcome types are adapted by RoomActor<E> and typed protocol adapters. Methods cover validated start_hand, apply_action, legal_actions, project_for, pending_outcome and commit_outcome; the last method requires the exact pending outcome ID and is called only after storage success. Resolution is internal to legal state progression, not arbitrary calls to resolve_showdown. Implement NLHE only; a fake non-poker test engine proves orchestration independence without implementing another product game. Production uses unbiased shuffling from cryptographic randomness seeded with fallible OsRng; entropy failure refuses a new hand. Never expose/log seed, deck, burns or unrevealed private cards. Burn one card before flop/turn/river. Heads-up button is SB, acts first preflop and last postflop; preserve BB progression on transition to heads-up. Use a documented moving-active-button cash-table policy, not tournament dead-button penalties. Track last FULL raise increment and each player's last acted wager level; cumulative short all-ins reopen rights per player, not through one global boolean. Folded contributions remain in pots but folded players cannot win. Return unmatched excess, independently settle every side pot, and distribute each remainder clockwise among tied winners beginning left of the button. A one-player fold win never reveals that player's cards. At a contested showdown, automatically reveal all non-folded participants; there is no muck/show-request UI. Reveals occur only after betting ends and the required board runout reaches showdown.

**C-4: settings, membership and administration.** Defaults: name required (1-64 chars), 6 seats (2-10 allowed), SB10/BB20, startingStack2000, automatic buy-in1000-10000, timer30s (15/30/60 offered), visuals enabled. Validate 0<SB<BB<=minBuyIn<=startingStack<=maxBuyIn<=C-2 cap. Optional room password8-128 chars is Argon2id-hashed off-runtime and never returned. Codes are 8 unambiguous uppercase alphanumeric characters from OS entropy, unique in the registry with bounded collision retry. Protected rooms remain listed with a locked badge; possession of a code never bypasses admission/password checks. All room discovery/mutation requires a registered or guest principal. Creator is admin and occupies one seat. Settings may change only before the first hand and with no seated player other than admin; never silently reset other players' stacks. Admin starts, requests pause after current hand, resumes between hands and requests close after settlement. No kick/chip confiscation or mid-hand parameter edits. First start requires at least two ready players; next hand starts automatically after a three-second committed-result display if unpaused and two eligible stacks exist. Join during play reserves a seat but participates only next hand. Rebuy is explicit, between hands, only for a zero stack, within automatic bounds or the custom fixed amount and the room circulating cap. Leaving a live non-all-in hand folds it, retaining the participant snapshot until settlement; leaving while all-in preserves showdown eligibility. Remove/cash out the ephemeral stack only after that participant's active hand settles. Admin transfers to longest-present connected seated player on departure (stable seat-index tie-break); do not allow anyone to claim ownership by ID.

**C-5: identity and REST.** UUID-based registered identity maps to normalized unique username (3-24 ASCII letters/digits/underscore), escaped display name (1-32 chars), PHC Argon2id password hash (password12-128 chars), and stored aggregates. Argon2id >=19MiB,t=2,p=1; cap concurrent hashing at4 and rate-limit registration/login/password admission. Opaque random session tokens are stored hashed; registered sessions in SQLite, guest/bootstrap sessions in bounded memory. GET /api/v1/session supplies identity/CSRF token or a ten-minute pre-auth session. POST /api/v1/auth/{register,login,guest,logout} always enforces exact Origin, JSON content type and CSRF; successful principal changes rotate sessions. Guests get a server-chosen Guest- suffix and badge, expiry24h, no persistent player stats/results and no cross-device recovery. Registered sessions have 12h idle and7d absolute expiry. Do not change principal while seated; require leaving first. Cookies are host-only, HttpOnly, SameSite=Strict, Path=/; Secure and __Host- prefix in HTTPS mode. Explicit local/LAN HTTP mode uses an ordinary cookie name and warnings, never Secure=false for a public HTTPS deployment. Logout/expiry closes associated WS. REST additionally exposes GET /api/v1/me/stats, GET/POST /api/v1/rooms, POST /api/v1/rooms/join-by-code, POST /api/v1/rooms/{id}/join, GET /health/live and /health/ready. All mutations and ownership checks execute through room actors, not shared copied states. No public user enumeration or passwords/credential query parameters.

**C-6: wire contract and synchronization.** JSON enums use type discriminators and explicit struct fields with unknown-field rejection; common client fields are protocolVersion=1, commandId, roomId/incarnationId, handId/turnId when applicable. Raise/bet toAmount means total committed on the current street, not incremental debit. Fold/check/call/all_in contain no client-defined outcome. Optional manual paymentSelection follows C-2. The principal comes ONLY from the session. Browser opens same-origin /ws with openholdem.v1; exact Origin and session validated before upgrade, then hello with CSRF token must arrive within5s before ANY protected snapshot. Commands: subscribe_lobby, subscribe_room, request_snapshot, player_action, set_sit_out, leave_room, rebuy and authorized start/pause/resume/close/update_settings. Server: welcome, lobby_snapshot/lobby_updated, room_snapshot/room_updated, command_result, room_closed, error. command_result includes accepted/rejected status, commandId, resulting revision and stable typed error, not unmasked state. Room snapshot contains public seats/stack/inventory/commitments, board/pots, phase, turnId/server deadline, server time, recipient's own cards/actions/bounds, approved showdown reveals, settlement status and committed last-result. Full fresh recipient-specific snapshots follow state changes; animations have movement IDs and never mutate balances. Never broadcast an unmasked state/event and redact later. On reconnect always reauthorize and obtain a fresh snapshot; no private event replay store.

Task18 contract resolution: `player_action` additionally requires `revision`, the canonical decimal-string u64 revision from the client's observed room snapshot. Map this exact received value into Actor ActionContext; never substitute the latest server revision at receipt and never weaken the actor guard. Task18 owns the coordinated Rust DTO/fixture/generated-schema/TS/runtime-validator regression update. Protocol is pre-release v1; missing, numeric, malformed and stale revisions must be rejected. Task26 auth worker owns no generated contract files or protocol.test.ts during this update; its REST contract remains unchanged.

Task19 contract resolution: preserve128 rooms,64-character names and65536-byte WS output cap. `lobby_snapshot` and `lobby_updated` carry a typed bounded lobby part instead of an entire over-cap snapshot: revision, partIndex, partCount, totalRooms and rooms. Counts/indices are bounded by128; empty lobby uses one part. The server produces all parts from one immutable complete revision, byte-bounds each full serialized event and enqueues each revision's part set atomically without dropping/reordering room critical events. HTTP Rooms retains complete LobbySnapshot. A bounded pure TypeScript assembler returns a complete LobbySnapshot only after every unique part and total room count agrees, rejects malformed/conflicting/duplicate-room sets, ignores stale revisions, resets partial state on disconnect, and discards superseded partial revisions as whole sets. Task19 owns canonical Rust/generated schema/TS/validator updates and the pure assembler; no UI components change. No room-count/size-limit reduction, truncation, implicit partial replacement or unbounded fallback is allowed.

Dedup uses (principal,room incarnation,commandId), body hash, max4096 room entries and ten-minute retry TTL. An identical retry returns the original result; different body with same ID rejects COMMAND_ID_REUSED. Lookup precedes stale-turn validation. Expired retries still cannot apply to a new TurnId. Revision/hand/incarnation guards reject stale snapshots. Only pending controls/animations are optimistic; server balances/outcomes remain canonical. Connection budget: two sockets per principal, input16KiB/frame/message, output64KiB max, queue32 entries with snapshot coalescing, finite write buffer, no compression/unmasked frames, heartbeat15s and dead connection30s. Use per-principal limits (100 messages/minute plus burst10); do not cap a shared LAN/NAT below the100-player target. Limit total sessions/connections and HTTP unauthenticated traffic separately. Structured logs omit secrets and private cards.

**C-7: actor and clock.** Actor inbox capacity256 serializes all room mutations. Timer notifications carry HandId+TurnId+generation and enter the same mutation path. Compare monotonic server clock before accepting an action: at/after deadline apply check if legal, otherwise fold, then reject stale action; no timeout ever folds an all-in participant. Old timer generations are no-ops. Disconnect keeps the current hand live until its normal deadline and marks sit-out for the next hand. Hold disconnected seat120s, deferring release while active/all-in or settlement pending. Reconnect to same principal restores a held seat; missed/folded actions cannot be undone. Require explicit sit-in for a later hand. Actor reads/snapshots remain serviceable during async DB settlement; completed-write results return through a typed actor command, not an unbounded/blocking wait. While settling, reject wagers and disallow a new hand/settings/rebuy/close that would bypass the pending outcome.

**C-8: durable completed-hand boundary (release blocker).** Freeze every dealt participant's principal/user mapping and starting stack at hand start, including future folders/disconnects/leavers. Engine produces immutable PendingOutcome with unique HandId, participant snapshot, end stacks, unmatched refunds, awards, won/showdown flags and canonical payload hash. It does NOT finalize awards in public state until commit_outcome. Phase flow is playing -> settling -> committed result display -> next hand/paused/closed. Publish settling without final result/awards; one bounded shared persistence coordinator (queue256) writes to the SAME SQLite DB. Use WAL, foreign_keys=ON, synchronous=FULL, explicit5s busy timeout, bounded pool (4 connections), local named volume. Verify linked SQLite >=3.51.3 or documented patched backport, and document that host storage/fsync correctness still matters.

In ONE transaction insert completed_hands(HandId PK, room/incarnation IDs, completed time, payload hash); insert registered participant hand_results unique(HandId,UserId); and update each user_stats aggregate ONLY if the new hand insertion succeeded. Guest identity/results are not stored; a guest-only hand may store its anonymous completion marker/hash. Folded, departed and zero-net registered participants are included. If HandId already exists, compare frozen hash/results and return AlreadyCommitted without touching aggregates; conflicting payload is a permanent invariant error. No chips committed mid-hand, buy-ins, cash-outs or previews update historical stats. handsPlayed counts every dealt participant in a committed hand; handsWon counts receipt of a positive pot share excluding unmatched refund (ties count); showdownsPlayed counts non-folded participants in a contested showdown; showdownsWon counts those receiving a share there; chipsWon/chipsLost sum positive/negative PER-HAND NET endStack-startStack separately. Ratios are derived, zero denominator displays not available. No history containing private cards is persisted.

Retry SQLITE_BUSY/LOCKED or ambiguous transport acknowledgement with the SAME immutable HandId/payload: waits100ms,250ms,500ms,1s,2s,5s (max6 retries), then persistence_failed pause. After operator fixes storage, admin resume retries that same outcome; it must not begin a new hand until committed. Schema/hash/invariant errors pause immediately. Database failure details are sanitized for clients but logged without secrets. Logout/leave must not drop registered results. Graceful shutdown refuses new rooms/hands, drains finished settlements up to30s, never turns unfinished playing hands into completed ones. SIGKILL/power loss before commit may lose the pending unacknowledged hand; it is not advertised as completed. After commit, even if the acknowledgement is lost, the outcome is stored exactly once. Active rooms are not recreated after restart; clients show room unavailable and return to hub, while account stats include every prior committed hand and none of the interrupted hand.

**C-9: frontend and QA behavior.** Auth/lobby/profile/room creator/table routes, connection banners, guest badge, protected-room admission, chip toggles/settings all function. Seats are stable2-10 with local player positioned consistently; board/pots/cards/chip tray support numeric mode, exact counts and bounded rendering. Bet modal offers denomination clicks, bigint text amount, legal-range slider and all-in shortcut; keep amount entry exact and number conversion restricted to C-2-bounded slider range. Pending action disables repeat submission; rejection restores controls and shows actionable error. Timer uses server offset plus monotonic browser elapsed time, never decides timeout. Show settling/persistence failure rather than optimistic winnings. Phone portrait390x844 and320x568, landscape844x390, tablet768x1024, desktop1440x900 and200% zoom: no accidental overflow/clipped actions, >=44px touch targets, keyboard controls/focus/error labels, reduced-motion support, sufficient contrast, accessible card/seat descriptions. Agent captures light/dark screenshots for phone/desktop and checks seat count/action hitboxes; screenshot existence alone is not a pass.

**C-10: hosting, capacity and public release.** Multi-stage Rust and Node builds; frontend runtime is Caddy static hosting, NOT vite preview. Compose publishes only proxy ports, mounts one named volume directory containing SQLite DB/WAL/SHM, runs backend non-root, sets explicit PUBLIC_URL/allowed origin, and forwards API/WS with suitable upgrade/timeouts. Default local run is docker compose up --build -d at localhost:8080; LAN setup sets PUBLIC_URL to LAN address and explicitly enables local HTTP; public domain deployment uses Caddy TLS and Secure cookies. No cloud/CDN or paid dependency. Supported backup uses SQLite VACUUM INTO/Online Backup or a stopped/quiesced copy, not main-db-only live copying. README warns docker compose down -v destroys data. Health readiness checks migrations/DB and liveness does not mutate state.

Load gate: actual release containers on recorded local SSD reference host >=4vCPU/4GiB, seeded isolated registered sessions,100 active WS players,10x10 and50x2 shapes,60s warm-up+600s measured each, at least20 legal actions/sec aggregate, repeated hands/settlements/lobby traffic. Require p95 command ack<=150ms,p99<=500ms,p99 healthy settlement<=2s, zero unintended timeout actions/disconnects/incorrect results, backend RSS<=1GiB and no sustained memory/queue growth. Capture hardware, image/toolchain/SQLite versions, protocol samples, DB aggregates, retries and percentiles. These are LOCAL reference-host gates, not internet latency guarantees. CI runs a shorter concurrency smoke; full load/crash gate is agent-run before release. No public test fixture endpoints; fixtures seed only disposable DB/session credentials. Capacity beyond100 requires new verification.

**C-11: evidence, facts and limitations.** Primary sources: Axum https://docs.rs/axum/0.8.9/axum/extract/struct.WebSocketUpgrade.html ; SQLx https://docs.rs/sqlx/0.9.0/sqlx/sqlite/struct.SqliteConnectOptions.html ; SQLite https://www.sqlite.org/wal.html and https://sqlite.org/backup.html ; TDA https://www.pokertda.com/view-poker-tda-rules/ ; Argon2 https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html ; WS https://cheatsheetseries.owasp.org/cheatsheets/WebSocket_Security_Cheat_Sheet.html ; DTO https://docs.rs/ts-rs/12.0.1/ts_rs/ ; OsRng https://docs.rs/rand/0.9.2/rand/rngs/struct.OsRng.html ; Vite https://vite.dev/guide/static-deploy . All retrieved during planning; library API compatibility must be rechecked if pinned releases change. Repository observations are only empty product surface, not a verified clean Git index. Mandatory worker preflight must preserve unrelated edits.

Planning tooling deviation: parent had no terminal; read-only helper executed scaffold-plan.mjs pure builder exports (exit0), parent wrote exact generated skeletons with apply_patch, then filled them. Native Metis failed twice to launch due configured unavailable opencode/gpt-5-nano; fallback read-only gap audit completed and its settlement/participant/idempotency/verification findings are incorporated. This is not a native Metis receipt or high-accuracy approval. Do not alter OpenCode configuration to fix tooling as part of this project.

### Must NOT have (guardrails, anti-slop, scope boundaries)

Contract clarifications binding on the owning tasks: a permitted pre-first-hand settings change revalidates/reassigns only the sole admin's initial stack/inventory, with no historical-stat effect. On admin departure prefer the longest-present connected seat, otherwise the longest-present held seat; empty rooms close after30s only when no live/pending outcome exists. After restart registered sessions return to the hub; ephemeral guests return to entry to create a fresh identity before using the hub. Repeated/late persistence receipts are bound to the frozen outcome: stale failures cannot regress a successfully committed hand, and repeated success cannot award/publish/start another hand twice.

Additional internal defaults: max512 live WS connections and4096 ephemeral bootstrap/guest sessions, max128 simultaneous HTTP auth jobs with only4 active password hashes, HTTP JSON bodies<=16KiB. Login/registration/password admission are limited per source IP to60/minute with burst20; session/principal failures additionally10/minute; room creation3/10min per principal and128/hour per IP. The100-player harness seeds disposable registered sessions to avoid confusing onboarding rate limits with gameplay capacity. Registered PlayerId is stable in users.player_id; guest PlayerId is ephemeral. Allow one active seat per principal server-wide, with an idempotent rejoin to the same held seat and no new grant. Chip solvers themselves are pure synchronous code; admission/service adapters own bounded spawn_blocking/cache scheduling, not networking inside the engine. Generic extension proof checks strict fake-adapter transport fields and recipient projection, not an impossible guarantee that a future trusted plugin author cannot write a privacy bug.

Snapshot-coalescing clarification: acknowledgements, committed-hand completion and next-hand-start room_updated messages are non-coalescible critical FIFO events. Add changeKind=hand_completed|hand_started|state_changed to room_updated DTOs; only ordinary state_changed snapshots may be replaced by a newer snapshot. Writers send critical revisions before newer ordinary snapshots; a full critical queue closes the slow connection rather than blocking the actor or dropping completion. Reconnect still obtains fresh authorized current state/last committed result, not private replay. Task18's backpressure QA and task22's event-order QA must assert this distinction on an intentionally slow socket.

- No chat, rules/tutorial UI, bots/AI, payments/real money, rake, tournaments, blind escalation, spectators, runtime-loaded plugins, Redis/cluster orchestration, PostgreSQL adapter or persisted live-hand recovery.
- No whole-state serialization, client-chosen identity/awards, opponent hole cards before approved showdown, raw credentials in logs/URLs, floating money, greedy arbitrary-denomination claims, or UI-only validation.
- No stats on incomplete hands; no periodic eventual flushing instead of C-8; no next hand after an uncommitted outcome; no duplicate aggregate application after retry.
- No invented legal LICENSE or gambling/compliance assertion. Preserve any owner-provided licensing later; public GitHub readiness is not permission to choose legal terms for the owner.
- No 'scales well beyond100' guarantee without new benchmarks; no helper-written product code during planning; no edits outside .omo by this planner.

## Verification strategy
> Zero human intervention - all verification is agent-executed.
- Test decision: TDD for Rust engine/chips/auth/persistence/masking/actor invariants using cargo test, proptest and Tokio paused-time tests; tests-after for React components using Vitest/Testing Library and Playwright. Every task includes implementation and its regression tests, not a deferred testing wave.
- Evidence root E = currentAttemptDir supplied by the execution harness; outside a loop E=.omo/evidence/openholdem-platform. Write task-N-happy.log and task-N-failure.log containing exact invocation, exit status, executed-test count and assertions, plus named screenshots/traces/JSON where specified. Missing executable, zero matched tests, skipped test or unavailable Docker/browser is BLOCKED, never PASS.
- Exact task QA commands below refer to files/tests that that task creates. For Rust named tests use --exact and assert one executed test; Vitest/Playwright filters must execute at least one matching case. Run red tests before implementation for TDD tasks and retain red/green evidence. Full release validation additionally runs cargo fmt --check, clippy -D warnings, all tests, frontend lint/typecheck/build and Compose/browser/load/crash gates.
- Commands are given as argument vectors; on this Windows checkout use PowerShell-compatible invocation (npm.cmd where needed), never an injected bash-style && prefix. Record command logs rather than trusting child summaries. Agent performs QA itself; no human testing is an acceptance prerequisite.

## Execution strategy
### User override: single checkout only

All further implementation, tests, builds, review and state writes run only in `C:\Users\leovo\Desktop\Programmieren\HostedPoker`. Do not create or resume sibling worktrees. The user explicitly requests consolidating relevant source/history/local data from `HostedPoker-wt`, verifying preservation, then moving that directory to the Windows Recycle Bin. This overrides earlier worktree-per-task/wave instructions. Preserve unique uncommitted files and metadata in the ignored `.omo/evidence/worktree-consolidation/` archive; do not copy rebuildable target/node_modules/dist caches. Never permanently delete the sibling directory or empty the Recycle Bin as a fallback.

Urgent disk-footprint priority: the user also reports MAIN above50GB and explicitly requests drastic reduction. Pause coding/build workers, measure MAIN generated artifacts, remove verified rebuildable caches without touching source/history/databases/env/preservation archives, and establish lightweight shared Cargo dev/test output settings before further heavy builds. This MAIN cache cleanup is distinct from the still-unapproved permanent deletion of the old sibling folder.

### Parallel execution waves
> Target 5-8 todos per wave. Fewer than 3 (except the final) means you under-split.

| Wave | User phase | Tasks | Delivery |
| --- | --- | --- | --- |
| 1 | Architecture/data contracts | 1-6 | Tooling, typed boundaries, schemas and chip foundations |
| 2 | Core poker/chip engine | 7-12 | Shuffle, evaluator, lifecycle, betting, pots and privacy |
| 3 | Multiplayer foundations | 13-18 | Durable repositories, identities, actors and WS transport |
| 4 | Multiplayer completion | 19-24 | Lobby/admin/membership, durable gate and adversarial integration |
| 5 | Frontend foundations | 25-30 | Chip utilities, auth shell, hub/creator/table and WS store |
| 6 | Frontend interactions/polish | 31-36 | Chips/betting/actions, responsive QA, end-to-end play and shutdown |
| 7 | Docker/docs/release | 37-42 | Images, Compose, CI, load/crash gates, docs and extension proof |

Respect dependencies within each wave; wave membership does not authorize racing dependent edits. Parallelize only ready tasks with disjoint owned files. A worker may not edit another task's module, Cargo manifest, generated types or central routes concurrently: send required integration edits to the lead, which serializes them and runs affected checks. Task 1 owns initial manifests/toolchains, task 4 owns protocol generation. Each task owns the paths named in its What to do section and its matching tests; the lead owns final module exports/router integration. Finish implementation and task QA together. Do not parallelize a betting invariant across workers: task10 is one cohesive correctness problem.

Preflight in worker: verify the MAIN working directory, read actual ancestor/project AGENTS instructions, run read-only Git status/index/history with the git-master skill and Windows-compatible syntax, and preserve unrelated modifications/untracked files. Work exclusively in the main checkout per the user override; no new worktree or duplicate build caches. Never infer a clean worktree from this plan's greenfield observation. Install tools only under the execution session's normal permissions.

Execution setup receipt (not an implementation task):
  - [x] Plan-only baseline `7bf7f0d4bb851b4b582426095dc6692dd95ca9c0` and isolated `feat/openholdem-platform-wave-1` worktree verified at `C:\Users\leovo\Desktop\Programmieren\HostedPoker-wt\openholdem-platform-wave-1`; no product files yet. Use only current-generation models; the resumed setup session is verified as `openai/gpt-6.1-sol`.

### Dependency matrix
| Todo | Depends on | Blocks | Can parallelize with |
| --- | --- | --- | --- |
| 1 | none | 2 | none until foundation exists |
| 2 | 1 | 3,4,5,6,7,8 | none until shared types exist |
| 3 | 2 | 4,9,17,42 | 5,6 |
| 4 | 2,3 | 12,18,25,30,42 | 5,6 |
| 5 | 2 | 13,14,38 | 3,4,6 |
| 6 | 2 | 9,11,16,25,28 | 3,4,5 |
| 7 | 2 | 9 | 8 |
| 8 | 2 | 11 | 7,9,10 when ready |
| 9 | 3,6,7 | 10,17 | 8 |
| 10 | 9 | 11,12,17 | 8 |
| 11 | 6,8,10 | 12,13,22 | none of its dependents |
| 12 | 4,10,11 | 18,24,29 | none of its dependents |
| 13 | 5,11 | 15,22,40 | 14,16,17 |
| 14 | 5 | 15,16,18 | 13 |
| 15 | 13,14 | 26,27 | 16,17,18 |
| 16 | 6,14 | 17,19 | 13,15 |
| 17 | 3,9,10,16 | 18,20,21,22,36 | 13,15 |
| 18 | 4,12,14,17 | 19,23,24,30 | 15 |
| 19 | 16,18 | 20,24,27,28 | 23 once ready |
| 20 | 17,19 | 21,24,28 | 23 once ready |
| 21 | 17,20 | 22,24,35 | 23 only after22 |
| 22 | 11,13,17,21 | 23,24,33,36,40 | none of its dependents |
| 23 | 18,22 | 24,30 | 19,20 if still unfinished |
| 24 | 12,18,19,20,21,22,23 | 35,39,40 | none of its dependencies |
| 25 | 4,6 | 28,31,32,39 | 26,30 when ready |
| 26 | 15 | 27,28,29,30 | 25 |
| 27 | 15,19,26 | 34,35 | 25,28,29,30 |
| 28 | 6,19,20,25,26 | 34,35 | 27,29,30 |
| 29 | 12,26 | 31,33,34 | 27,28,30 |
| 30 | 4,18,23,26 | 31,32,33,35 | 25,27,28,29 |
| 31 | 25,29,30 | 32,34 | 36 |
| 32 | 25,30,31 | 33,34,35 | 36 |
| 33 | 22,29,30,32 | 34,35 | 36 |
| 34 | 27,28,29,31,32,33 | 35,39 | 36 |
| 35 | 21,24,27,28,30,32,33,34 | 37,39 | 36 |
| 36 | 17,22 | 37,40 | 31-35 on disjoint files |
| 37 | 35,36 | 38,39 | none of its dependents |
| 38 | 5,37 | 39,40,41 | none of its dependents |
| 39 | 24,25,34,35,37,38 | 41,42 | 40 |
| 40 | 13,22,24,36,38 | 41,42 | 39 |
| 41 | 38,39,40 | 42 | none of its dependencies |
| 42 | 3,4,39,40,41 | final verification | none before release proof is ready |

## Todos
> Implementation + Test = ONE todo. Never separate.
<!-- APPEND TASK BATCHES BELOW THIS LINE WITH edit/apply_patch - never rewrite the headers above. -->
- [x] 1. Establish the English monorepo, pinned toolchains and executable test runners
  - What to do / Must NOT do: Create backend/Cargo.toml, lib.rs/main.rs, frontend/package.json and minimal Vite/React entry, TypeScript/Vitest/Playwright configs, lockfiles, formatting/lint settings and .gitignore. Frontend scripts: dev, build, lint, typecheck, test (vitest run), test:e2e (playwright test). Add a backend config smoke and frontend runner smoke with actual assertions; no silent zero-test success, product UI or game logic yet. Follow C-1/C-11 version/source and worktree preflight rules.
  - Closes: GAP-8.
  - Parallelization: Wave1; depends none; blocks2. Own foundation files; central integration remains lead-owned.
  - References: C-1,C-10,C-11; backend/src/lib.rs and frontend/vite.config.ts (new); official Vite static-deploy docs cited above; user English requirement.
  - Acceptance criteria: cargo check --manifest-path backend/Cargo.toml; npm --prefix frontend ci; npm --prefix frontend run typecheck; npm --prefix frontend run build all exit0 with locked dependencies.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test foundation configuration_defaults_are_valid -- --exact --nocapture; exactly one passes. Evidence E/task-1-happy.log.
  - QA failure: npm --prefix frontend run test -- src/foundation.test.ts -t "invalid configuration is rejected"; assertion catches malformed runtime config. Evidence E/task-1-failure.log.
  - Commit: Y; build: establish the Rust and TypeScript monorepo (split independent foundations as required by git-master).
  - Recommended task executor category: unspecified-high; coordinated multi-file tooling foundation.

- [x] 2. Define checked identity, money and lifecycle primitives
  - What to do / Must NOT do: Add backend/src/engine/{ids,money,types}.rs and backend/tests/domain_types.rs. Implement checked ChipAmount, signed net delta, typed UUIDs, streets/statuses and count limits. Wire amounts serialize as validated decimal strings, never a JSON bigint/unsafe number; no implicit cross-ID conversions or saturating arithmetic. Keep types transport-independent where possible.
  - Closes: GAP-1,GAP-2,GAP-8.
  - Parallelization: Wave1; depends1; blocks3,4,5,6,7,8.
  - References: C-2,C-6; task1 manifests; planned money.rs; ts-rs large-int docs in C-11.
  - Acceptance criteria: checked add/sub/multiply and parser properties hold at zero, limits and signed-net boundaries; rejected parsing never wraps or changes value.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test domain_types exact_money_round_trip -- --exact --nocapture. Evidence E/task-2-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test domain_types overflow_underflow_and_malformed_amounts_are_rejected -- --exact --nocapture. Evidence E/task-2-failure.log.
  - Commit: Y; feat(engine): define checked money and typed identities.
  - Recommended task executor category: quick; contained primitive module and direct tests.

- [x] 3. Specify the generic game engine and typed room adapter boundary
  - What to do / Must NOT do: Create backend/src/engine/traits.rs, nlhe/mod.rs shell and protocol/adapter.rs contract with synchronous GameEngine associated types and C-3 pending/commit outcome lifecycle. Define immutable participant snapshot and outcome data, typed engine errors and legal action bounds. Room-facing generic interfaces must not branch on poker rules, invoke premature showdown or depend on SQLx/networking. Add fake-engine contract tests, not another product game.
  - Closes: GAP-1,GAP-5,GAP-8.
  - Parallelization: Wave1; depends2; blocks4,9,17,42.
  - References: C-1,C-3,C-8; task2 identities/money; backend/tests/engine_contract.rs (new).
  - Acceptance criteria: fake engine fits identical actor-facing API; invalid/out-of-phase commit_outcome is rejected; engine crate modules remain free of runtime/DB imports.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test engine_contract non_poker_engine_uses_same_contract -- --exact --nocapture. Evidence E/task-3-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test engine_contract outcome_cannot_be_committed_before_resolution -- --exact --nocapture. Evidence E/task-3-failure.log.
  - Commit: Y; feat(engine): define generic game and pending outcome contracts.
  - Recommended task executor category: deep-high; cross-module extensibility and settlement invariants share one contract.

- [x] 4. Generate versioned REST/WS DTOs, schemas and serialization fixtures
  - What to do / Must NOT do: Create backend/src/protocol/{dto,events,errors,export}.rs, backend/tests/protocol_contract.rs, frontend/src/types/generated and JSON schemas using ts-rs plus serde-compatible schema generation. Define C-6 envelopes/events/amounts and stable typed errors. Generated files must derive from explicit safe transport types, never authoritative state; generate schema/TS deterministically and test actual JSON fixtures. Add frontend runtime validators against generated schemas (Ajv or equivalently pinned JSON-schema validator), not blind casts.
  - Closes: GAP-1,GAP-5,GAP-8.
  - Parallelization: Wave1; depends2,3; blocks12,18,25,30,42. Own generated artifacts.
  - References: C-2,C-6,C-11; task3 adapter; ts-rs12.0.1 docs; backend/tests/protocol_contract.rs (new).
  - Acceptance criteria: export test plus frontend typecheck pass; schemas reject unknown action fields/unsafe numeric amounts; protocol major mismatch has a defined rejection.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test protocol_contract generated_contract_matches_serialized_fixtures -- --exact --nocapture, then npm --prefix frontend run typecheck. Evidence E/task-4-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test protocol_contract invalid_version_identity_fields_and_numeric_money_are_rejected -- --exact --nocapture. Evidence E/task-4-failure.log.
  - Commit: Y; feat(protocol): generate safe versioned client contracts.
  - Recommended task executor category: deep-high; serialization, generated types and private-state boundary must agree.

- [x] 5. Create shared SQLite migrations and durability-safe initialization
  - What to do / Must NOT do: Add backend/migrations/0001_identity_and_results.sql and backend/src/db/{mod,connection}.rs. Tables: users, user_stats, sessions, completed_hands and registered hand_results; required PK/FK/unique/check constraints from C-5/C-8. Initialize one pool/path, WAL/FULL/foreign keys/busy timeout, embedded automatic migrations and SQLite patch/version check. Session token storage is hashed; no guest stats, balances or partial hands persisted.
  - Closes: GAP-3,GAP-6,GAP-7.
  - Parallelization: Wave1; depends2; blocks13,14,38.
  - References: C-5,C-8,C-11; SQLx0.9.0 connect/migrate docs and SQLite WAL source; backend/tests/database_schema.rs (new).
  - Acceptance criteria: fresh DB and second migration run succeed; inspect PRAGMAs/schema/SQLite version; failed/incompatible migration prevents readiness rather than serving a partially initialized DB.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test database_schema migrations_and_durable_pragmas_are_idempotent -- --exact --nocapture. Evidence E/task-5-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test database_schema invalid_schema_and_duplicate_result_are_rejected -- --exact --nocapture. Evidence E/task-5-failure.log.
  - Commit: Y; feat(db): establish durable identity and completed hand schema.
  - Recommended task executor category: quick; one migration and its narrowly scoped initializer/test surface.

- [x] 6. Implement validated chip configuration, exact change and inventory exchanges
  - What to do / Must NOT do: Add backend/src/engine/chips/{config,inventory,change,cache}.rs and backend/tests/chip_math.rs. Implement C-2 automatic playable distribution, fixed custom template, greedy only for the proven divisibility chain, bounded exact custom DP/cache and manual overpayment/refund. Bank exchanges preserve value; preserve initial custom counts, do not force denomination-count conservation or let rendering limit actual chips. Bounded solver work is off-runtime and tested at the circulating-value cap.
  - Closes: GAP-2,GAP-8.
  - Parallelization: Wave1; depends2; blocks9,11,16,25,28.
  - References: C-2,C-4; planned chip modules and chip_math.rs; collected arbitrary-denomination counterexample [1,3,4] for amount6.
  - Acceptance criteria: property tests prove inventory value, optimal custom result, valid change, cap rejection and numeric-mode equivalence; cache growth remains <=8 entries.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test chip_math custom_change_is_optimal_and_manual_change_conserves_value -- --exact --nocapture. Evidence E/task-6-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test chip_math malformed_templates_overflow_and_resource_exhaustion_are_rejected -- --exact --nocapture. Evidence E/task-6-failure.log.
  - Commit: Y; feat(chips): implement exact bounded inventories and change.
  - Recommended task executor category: deep-high; exact optimality, bounded complexity and virtual-bank conservation share invariants.

- [x] 7. Implement a unique 52-card deck and fail-closed cryptographic shuffling
  - What to do / Must NOT do: Add backend/src/engine/cards.rs and nlhe/deck.rs with ranks/suits, unbiased shuffle, burns and injected deterministic test entropy. Use fallible OsRng with compatible cryptographic PRNG; refuse start on entropy failure. No externally selectable seed, predictable fallback, shuffle logs or modulo-biased sampling.
  - Closes: GAP-1.
  - Parallelization: Wave2; depends2; blocks9; can parallelize8.
  - References: C-3; rand0.9.2 OsRng docs C-11; backend/tests/cards_rng.rs (new).
  - Acceptance criteria: every deck has52 distinct valid cards; deterministic test source makes fixtures repeatable; production construction uses OS-backed crypto source and exposes no seed.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test cards_rng seeded_test_decks_have_unique_cards_and_correct_burns -- --exact --nocapture. Evidence E/task-7-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test cards_rng entropy_failure_refuses_hand_without_mutation -- --exact --nocapture. Evidence E/task-7-failure.log.
  - Commit: Y; feat(nlhe): add secure deck and dealing primitives.
  - Recommended task executor category: quick; contained deck module with explicit entropy adapter.

- [x] 8. Build a bitwise hand evaluator with an independent correctness oracle
  - What to do / Must NOT do: Add backend/src/engine/nlhe/evaluator.rs and backend/tests/hand_evaluation.rs. Packed category/kicker score covers five-card evaluation and best5 of7 (21 subsets), including ace-low straight and suit-neutral ties. Add independent straightforward test evaluator, known fixtures, exhaustive five-card category histogram and sampled seven-card comparisons. Benchmark actual release evaluator; optimize only if measured engine/load goals require it, without changing semantics.
  - Closes: GAP-1,GAP-8.
  - Parallelization: Wave2; depends2; blocks11; can parallelize7,9,10.
  - References: C-3; planned evaluator/tests; standard five-card counts: high1302540,pair1098240,two-pair123552,trips54912,straight10200,flush5108,full-house3744,quads624,straight-flush40.
  - Acceptance criteria: all2,598,960 five-card combinations match histogram;100,000 seeded seven-card samples agree with independent oracle; benchmark report retained, no unmeasured 'fast' claim.
  - QA happy: cargo test --release --manifest-path backend/Cargo.toml --test hand_evaluation exhaustive_histogram_and_seven_card_oracle_agree -- --exact --nocapture. Evidence E/task-8-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test hand_evaluation duplicate_invalid_cards_and_kicker_traps_are_detected -- --exact --nocapture. Evidence E/task-8-failure.log.
  - Commit: Y; feat(nlhe): evaluate hands with exhaustive ranking coverage.
  - Recommended task executor category: deep-low; correctness can be settled by exhaustive and orthogonal tests.

- [x] 9. Implement hand participation, dealing and button/blind progression
  - What to do / Must NOT do: Add backend/src/engine/nlhe/{state,seating,deal}.rs and backend/tests/hand_lifecycle.rs. Freeze dealt participants/start stacks, implement2-10-player positions/streets, short blind all-ins, heads-up special ordering and transitions into heads-up under C-3/C-4. Sitting-out/new players are excluded until eligible next hand. No network clock or storage coupling.
  - Closes: GAP-1,GAP-6.
  - Parallelization: Wave2; depends3,6,7; blocks10,17; can parallelize8.
  - References: C-3,C-4,C-8; task3 participant snapshot; task7 deck; TDA Rule36-C in C-11.
  - Acceptance criteria: multiway and heads-up dealing/order fixtures pass; no participant change rewrites current starting stacks or committed identities.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test hand_lifecycle heads_up_and_multiway_blind_order_are_correct -- --exact --nocapture. Evidence E/task-9-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test hand_lifecycle insufficient_ready_players_and_mid_hand_participant_changes_are_rejected -- --exact --nocapture. Evidence E/task-9-failure.log.
  - Commit: Y; feat(nlhe): define participant and blind lifecycle.
  - Recommended task executor category: deep-high; positional transitions and frozen-hand membership depend on invariants.

- [x] 10. Implement the complete NLHE betting state machine and per-player raise rights
  - What to do / Must NOT do: Add backend/src/engine/nlhe/betting.rs and backend/tests/betting_rounds.rs. Implement fold/check/call/bet-to/raise-to/all-in, turn ownership, full increments, cumulative short-all-in reopening per player, BB option, short calls, street completion, no-further-betting runout and one-survivor resolution. Illegal actions return typed errors without mutation. Keep this cohesive algorithm in one task; do not use one global reopened flag or treat blind posting as voluntary action.
  - Closes: GAP-1,GAP-2,GAP-5.
  - Parallelization: Wave2; depends9; blocks11,12,17; can parallelize8 on separate files.
  - References: C-2,C-3,C-6; task9 states; TDA Rules45/49 and100->125->200 example; backend/tests/betting_rounds.rs (new).
  - Acceptance criteria: table-driven boundaries and property-generated legal/illegal sequences conserve value and progress correctly; at cumulative short raises A may raise while an intervening caller may not; min increment remains last full raise.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test betting_rounds cumulative_short_all_ins_reopen_per_player_and_preserve_minimum -- --exact --nocapture. Evidence E/task-10-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test betting_rounds illegal_actions_leave_state_and_chips_unchanged -- --exact --nocapture. Evidence E/task-10-failure.log.
  - Commit: Y; feat(nlhe): implement authoritative no-limit betting progression.
  - Recommended task executor category: ultrabrain; one tightly coupled betting correctness problem, not independently splittable flags.

- [x] 11. Resolve side pots, unmatched refunds, ties and pending awards
  - What to do / Must NOT do: Add backend/src/engine/nlhe/{pots,settlement}.rs and backend/tests/pot_settlement.rs. Form contribution layers including folded money, calculate eligible winners, return unmatched excess, independently distribute each tied pot and odd remainder clockwise left of button. Produce immutable PendingOutcome/end inventories and checked net results; commit_outcome publishes exact prepared awards only once. Do not award before C-8 confirmation or merge side pots before splitting.
  - Closes: GAP-1,GAP-2,GAP-6.
  - Parallelization: Wave2; depends6,8,10; blocks12,13,22.
  - References: C-2,C-3,C-8; evaluator8, betting10, chip solver6; TDA Rules21/23; backend/tests/pot_settlement.rs (new).
  - Acceptance criteria: multiple all-ins/folded contributors/zero-stack/board ties fixtures and conservation properties pass; every award/refund reconciles to prepared participant end stacks.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test pot_settlement side_pots_refunds_and_odd_chips_conserve_every_unit -- --exact --nocapture. Evidence E/task-11-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test pot_settlement folded_winners_and_duplicate_or_unconfirmed_awards_are_rejected -- --exact --nocapture. Evidence E/task-11-failure.log.
  - Commit: Y; feat(nlhe): settle exact pots into immutable pending outcomes.
  - Recommended task executor category: deep-high; conservation and durable-award separation must be argued together.

- [x] 12. Implement private player views and explicit showdown disclosure
  - Verification receipt: parent reviewed projection and seat-ownership repair 3793594, independently reran all fourteen privacy/seat regressions, full 162 Rust tests and six doctests, fmt, strict Clippy and build. Tasks11-14 subsequently delivered to ROOT at 8e133c1 with 199 combined Rust tests and six doctests passing. Rust LSP timed out; compiler gates passed.
  - What to do / Must NOT do: Add backend/src/engine/nlhe/view.rs and backend/tests/state_masking.rs. Project safe DTOs with own cards, public board/pots, own legal bounds and approved public reveals; no opponents' hidden/folded cards, burns or deck. Automate all-live reveal only at contested showdown and keep uncontested winner private. Ensure errors and settling views cannot expose uncommitted awards/private internals. Test serialized payloads recursively, not just rendered fields.
  - Closes: GAP-1,GAP-5.
  - Parallelization: Wave2; depends4,10,11; blocks18,24,29.
  - References: C-3,C-6,C-8; generated DTOs4; backend/tests/state_masking.rs (new); OWASP message-level authorization C-11.
  - Acceptance criteria: captures for every seat across all streets/invalid actions/fold win/showdown contain only entitled cards; deck/seed cannot be serialized through any transport type.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test state_masking own_cards_and_legitimate_showdown_are_projected -- --exact --nocapture. Evidence E/task-12-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test state_masking opponents_folded_cards_deck_and_errors_never_leak -- --exact --nocapture. Evidence E/task-12-failure.log.
  - Commit: Y; feat(nlhe): project recipient-safe state and showdown reveals.
  - Recommended task executor category: deep-low; serialized evidence can settle privacy behavior.

- [x] 13. Implement atomic completed-hand storage and idempotent statistics
  - Verification receipt: preserved draft recovered through 704a97f; parent reviewed all ten owned paths, reran 163 Rust tests plus six doctests, fmt and strict Clippy, and independently reran both required exact filters (one passing case each). Tasks11-14 subsequently delivered to ROOT at 8e133c1 with 199 combined Rust tests and six doctests passing.
  - What to do / Must NOT do: Add backend/src/db/{hands,stats,persistence}.rs and backend/tests/completed_results.rs. Canonically hash frozen outcomes; in one transaction insert hand marker, every registered participant result and aggregates conditional on NEW hand insertion. Existing identical hand returns AlreadyCommitted; changed payload rejects without updates. C-8 net/win/showdown definitions are normative. Provide bounded shared writer coordination and injectable test failure/ambiguous acknowledgement adapters; no partial-hand flushing, guest profile results or private-card history.
  - Closes: GAP-3,GAP-6,GAP-7.
  - Parallelization: Wave3; depends5,11; blocks15,22,40; parallel14/16/17 when ready.
  - References: C-5,C-8; migrations5; pending outcome11; backend/tests/completed_results.rs (new); SQLx transaction/WAL references C-11.
  - Acceptance criteria: folded/departed/zero-net registered participants all receive one result; rollback leaves marker/results/stats unchanged; retry after committed-but-lost ack applies aggregates once.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test completed_results atomic_results_and_ambiguous_commit_retry_apply_once -- --exact --nocapture. Evidence E/task-13-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test completed_results rollback_conflicting_hash_and_partial_participants_are_rejected -- --exact --nocapture. Evidence E/task-13-failure.log.
  - Commit: Y; feat(db): atomically persist idempotent completed hand statistics.
  - Recommended task executor category: deep-high; ambiguous commit and aggregate identity require a single transactional contract.

- [x] 14. Implement registered, guest and bootstrap session security
  - What to do / Must NOT do: Add backend/src/auth/{passwords,sessions,csrf,principal,limits}.rs and backend/tests/auth_security.rs. Implement C-5 Argon2id/off-runtime hash limit, hashed opaque tokens, DB registered sessions, bounded ephemeral guest/bootstrap sessions, expiry/rotation, exact Origin and CSRF policy, cookies, rate limits and logout revocation hooks. Guest UUID/name alone never authenticates. No JWT/localStorage token shortcut, hardcoded secret or cross-device guest recovery.
  - Closes: GAP-3,GAP-5.
  - Parallelization: Wave3; depends5; blocks15,16,18; parallel13.
  - References: C-5,C-6; task5 sessions schema; OWASP password/session/CSRF docs linked in draft; backend/tests/auth_security.rs (new).
  - Acceptance criteria: PHC hashes use minimum parameters; secure and explicit-LAN cookie fixtures match policy; rotation invalidates old token; auth resource use is bounded under floods.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test auth_security registered_guest_and_bootstrap_sessions_rotate_and_expire -- --exact --nocapture. Evidence E/task-14-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test auth_security spoofed_ids_csrf_origins_and_old_tokens_are_rejected -- --exact --nocapture. Evidence E/task-14-failure.log.
  - Commit: Y; feat(auth): secure registered and ephemeral guest sessions.
  - Recommended task executor category: deep-low; official security contracts and adversarial tests settle implementation choices.

- [x] 15. Expose authenticated session, account and lifetime statistics endpoints
  - Delivered MAIN verification: independent AdversarialVerify confirmed / APPROVE atb926f472,237 Rust+7docs and11 actual curl requests/67assertions; original malformed-path rejection resolved. Parent reread audit/fix and reran21 API/actor cases. See task-15-audit.md delivered-MAIN recheck. MAIN-only work; no sibling execution.
  - Gate repair: independent malformed-path REJECT repaired at173cc94c0c34e17fa2b74315a9124a457ef6fd4b with Result<Path,PathRejection> mapping and2 router regressions;209 Rust+6docs,5curl/26assertions pass. Parent reran14 API/protocol tests. Independent fix recheck pending; original REJECT retained in task-15-audit.md.
  - Recovery progress: retained Task15 implementation completed at4686e7c909dffa0aad4d3711fae3a1462cc0c5d9;207 Rust tests+6 doctests,77 frontend tests and26 real HTTP requests/91 assertions claimed. Independent verification pending; no main delivery claimed. Executor session ses_eb78dd8a0ffeHVf2ssm3HYu5ZZ.
  - Recovery: task15 worktree exists at baseline 8e133c1; session ses_ebad7faebffe3VEua39M2Un8gB completed baseline verification only. Continue that session. Protocol-owned scope is authorized to add GuestStatsUnavailable / GUEST_STATS_UNAVAILABLE, return guest GET own-stats HTTP403 in the existing Error envelope, regenerate schema/TS, and test fixtures/validators; bootstrap/unauthenticated remains401, registered stats unchanged.
  - What to do / Must NOT do: Add backend/src/api/{session,auth,stats}.rs and backend/tests/auth_api.rs. Implement GET session and register/login/guest/logout/me-stats with C-5 validation and C-8 definitions; typed JSON errors/statuses, no stack/account changes while seated. Guests see a clear nonpersistent-stats response; no user enumeration or arbitrary-user stats access. Logout triggers connection revocation through the established hook.
  - Closes: GAP-3,GAP-6.
  - Parallelization: Wave3; depends13,14; blocks26,27; parallel16/17/18.
  - References: C-5,C-8; repositories13 and security14; backend/tests/auth_api.rs (new).
  - Acceptance criteria: real Axum request tests cover bootstrap-CSRF, registration, login, duplicate normalized username, logout and own exact stats; no unrelated user's result can be requested.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test auth_api register_login_guest_and_own_stats_flow -- --exact --nocapture. Evidence E/task-15-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test auth_api bad_credentials_foreign_stats_and_guest_persistence_are_denied -- --exact --nocapture. Evidence E/task-15-failure.log.
  - Commit: Y; feat(api): expose identity and lifetime statistics flows.
  - Recommended task executor category: quick; thin endpoint wiring over completed repositories/security.

- [x] 16. Implement bounded room registry, code/password admission and initial stacks
  - Delivered into MAIN atb926f472 with source blobs preserved and combined237 Rust+7docs gates passing; earlier isolated-delivery notes below are historical.
  - Verification: independent AdversarialVerify confirmed / APPROVE at36b45217c5592ac6c01a1283fc88fa8b60b24066, 212 tests plus6 doctests, full fmt/Clippy/check/build and13 standalone public-API scenarios; parent read all15 paths, reran10 admission/settings/cancellation tests and fmt. Rust LSP timed out. Integration into ROOT remains a separate pending delivery step; do not reimplement. See task-16-audit.md.
  - What to do / Must NOT do: Add backend/src/ws/{registry,admission}.rs and backend/tests/room_admission.rs. One shared registry creates typed room handles/incarnations/codes with limits; validate C-2/C-4 settings and admission passwords off-runtime; creator admin/seat and initial inventories are authoritative. Maintain membership bound to principals, not code alone. No distributed registry, guessed room access or duplicate seat claims.
  - Closes: GAP-2,GAP-3,GAP-5.
  - Parallelization: Wave3; depends6,14; blocks17,19; parallel13/15.
  - References: C-2,C-4,C-5; chip config6; sessions14; backend/tests/room_admission.rs (new).
  - Acceptance criteria: concurrent claims cannot overfill room or give one principal multiple active seats; one server can create independent rooms all pointing to the same DB service, not per-room databases.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test room_admission public_and_password_code_admission_assigns_exact_stacks -- --exact --nocapture. Evidence E/task-16-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test room_admission wrong_password_full_room_duplicate_seat_and_room_limit_are_denied -- --exact --nocapture. Evidence E/task-16-failure.log.
  - Commit: Y; feat(rooms): add bounded registry and authenticated admission.
  - Recommended task executor category: deep-low; observed concurrency tests and documented limits settle registry behavior.

- [x] 17. Build the generic room actor, monotonic turns and stale-timer guards
  - Delivered MAIN verification: independent AdversarialVerify confirmed / APPROVE atb926f472,all23 actor paths reviewed,237 Rust+7docs,5 actor repetitions and real/fake mailbox plus orthogonal admission/deadline/receipt probes. Parent read audit/core implementation and reran21 API/actor cases. See task17-audit.md; actual durable DB integration still belongs22.
  - Current progress: retained actor completed/committed at52c8e08ba522daad24cd622784cd22793b5e0c60;227 Rust tests+7docs and real/fake mailbox consumer claimed, parent reran26 library/actor cases. Independent approval pending; see task17-learnings.md. Do not reimplement.
  - Recovery progress: worker access recovered for Task15; retry actor from independently verified Task16 commit36b4521, preserving any physical draft if present.
  - What to do / Must NOT do: Add backend/src/ws/{actor,commands,clock}.rs and backend/tests/room_actor.rs. Own E through RoomActor<E>; use bounded inbox and typed system commands, C-7 deadline precedence/check-or-fold, generation guards and generic pending settlement interface. Do not hold locks across network IO, block the actor on a long database future, let a stale timer affect another hand or let clients manufacture system commands.
  - Closes: GAP-1,GAP-5,GAP-8.
  - Parallelization: Wave3; depends3,9,10,16; blocks18,20,21,22,36; parallel13/15.
  - References: C-3,C-7,C-8; task3 adapter; engine9/10; registry16; backend/tests/room_actor.rs (new).
  - Acceptance criteria: paused-time tests prove no premature timeout, exact boundary precedence, stale generation no-op, all-in preservation and one mutation path; fake engine works with identical orchestration.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test room_actor monotonic_turns_and_generic_engine_are_serialized -- --exact --nocapture. Evidence E/task-17-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test room_actor stale_timer_races_and_forged_system_commands_do_not_mutate -- --exact --nocapture. Evidence E/task-17-failure.log.
  - Commit: Y; feat(ws): serialize room actions and authoritative timers.
  - Recommended task executor category: deep-high; timer/action ordering and generic actor state require invariant-based design.

- [x] 18. Authenticate WebSockets and emit only recipient-safe bounded messages
  - Delivered MAIN approval: independent AdversarialVerify confirmed / APPROVE at2a93434880a49787f20e99da3016c5247d6e7e08;275 Rust+7docs,200 frontend, exact filters1each,48 socket cases and4 actual128-hand slow-reader stress runs with healthy256criticalevents each. Fresh actualHTTP/WS consumer proved privacy/denials/logout and current-turn revision-only rejection. Parent read coretransport/fix and reran12socket cases. See task18-audit.md. Future19-24/release not certified.
  - Current transport draft exists in MAIN (handler/connection/codec/delivery/actor transport/budgets and ws_security tests); parent ran10 real-socket tests successfully. Before approval, resolve Delivery::push/bind try_lock contention closing healthy sockets, then finish full gates/manual wire/independent review. No Task18 completion yet.
  - Incremental progress:18a required revision DTO/generated contracts and18b bounded outbound queue implemented in MAIN, independently parent-read and tested257 Rust/200 frontend cases plus both actual public-library consumers. Actual authenticated connection/handler18c and original real-socket gates remain pending; parent18 is NOT complete. See task18ab-parent-verification.md.
  - Contract decision resolved: add required decimal-string player_action revision and regenerate canonical contracts under Task18 ownership; preserve actor stale-revision validation. Continue session ses_eae9449e6ffeA8WlvhmIgwMDXu, no more investigation-only escalation for this settled choice.
  - What to do / Must NOT do: Add backend/src/ws/{handler,connection,codec}.rs and backend/tests/ws_security.rs. Enforce session/Origin/subprotocol then timed CSRF hello; authorize each subscription/action. Connect safe views12 to bounded/coalescing writers, heartbeat and limits from C-6; logout/expiry kills session sockets. Before valid hello send no room/private state; no credential in query string, raw DTO dump logs or room-wide unmasked broadcast.
  - Closes: GAP-1,GAP-3,GAP-5.
  - Parallelization: Wave3; depends4,12,14,17; blocks19,23,24,30; parallel15.
  - References: C-5,C-6,C-7; DTO4/view12/session14/actor17; official Axum WS and OWASP sources C-11; backend/tests/ws_security.rs (new).
  - Acceptance criteria: real upgraded sockets capture correct masked JSON; unauthenticated/untrusted/expired/oversized/slow clients fail safely without blocking other players or growing queues.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test ws_security authenticated_hello_receives_only_authorized_projection -- --exact --nocapture. Evidence E/task-18-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test ws_security bad_origin_expiry_oversize_and_backpressure_are_enforced -- --exact --nocapture. Evidence E/task-18-failure.log.
  - Commit: Y; feat(ws): secure upgrades and bounded player projections.
  - Recommended task executor category: deep-low; framework docs and wire-level tests establish correctness.

- [x] 19. Expose live lobby discovery, room creation and code joining
  - Landed live source in5a5344a. Final approval/evidence are in task19-final-audit.md and task19-poison-fix.md. User requests pause now that current backend todos are complete; no task20 implementation or later phase is started.
  - Completed final gate: recovered independent full review found one broker-poison failure-path blocker; parent reproduced four RED cases and repaired fail-closed locking. Fresh independent delta reviewer ses_e96b8b73fffeno7Qb7GRNbsp3y APPROVED and independently ran7broker tests. Parent final374backend tests incl7docs,239frontend tests,Clippy,fmt,build and actual HTTP+WS consumer pass. This is working-lane independent approval, not a successful Oracle/high-accuracy claim. User requests PAUSE after landing/evidence; do not start20. Frontend26 remains[~].
  - [x] Live implementation and parent QA complete: preserved broker draft repaired for established-subscription recovery, bounded pending/in-flight acknowledgements, privacy/expiry,128-room multipart,slow-reader isolation and FIFO. Parent final370backend tests incl7docs,239frontend tests,fmt/all-targetClippy/build and independent HTTP+WS consumer pass. Source is frozen for final independent task19 review; parent19 remains unchecked until its verdict.
  - Resumed after quota interruption: preserved live draft compiles and its first5real socket cases pass after parent repairs to test-clock Debug and pending-settlement cleanup. A bounded completion pass is working on capture-failure recovery/remaining edge evidence; live completion and independent gate remain pending. Snapshot source omitted from initial staging was added in follow-up751cb85. No tool configuration or history rewrite.
  - [x] 19b runtime/REST checkpoint implemented and parent-verified ate0add23/dec1134: authenticated GET, all three real POST routes, actual actor/lease lifetime, exact CSRF/password/ID/code policy and quota-before-preparation regression. Parent357tests including7docs,fmt/all-targetClippy and independent runtime/TCP consumers pass. Live subscriptions and final independent parent19 gate remain open; see task19b-parent-qa.md.
  - Execution update: broad19b executor timed out without source edits. Resume in bounded implementation slices: authenticated authoritative HTTP discovery, production create/join actor lifetime, then live atomic multipart subscriptions. Use rtk commands; do not repeat solver ownership research or mark parent19 complete from a prerequisite.
  - [x] 19c solver ownership prerequisite approved and landed at23e2e89/884d84e (documentation be7a7b6): preserved implementation completed with saturation/reuse/cancellation/constructor/real-actor regressions; parent325Rust+7docs and239frontend gates pass; independent Oracle APPROVE. See task19c44-audit.md. Actual HTTP/live-lobby19b remains the next implementation step, not complete.
  - Settled prerequisite19c: implement budgeted immutable shared solver leases (C2 resolution) so production custom-room actors can borrow tables synchronously without violating cache ownership or limiting active custom configurations to8; then resume19b actual API/lobby service. Reuse original non-Clone ChangeTable and one shared service cache/worker.
  - [x] 19a bounded multipart prerequisite delivered atb675ff2:286 Rust+7docs/239 frontend claimed, parent read core DTO/chunker/atomicqueue/assembler and regressions, reran11 Rust cases+39 frontend cases including actual Rust-to-TS128-room queue-frame reconstruction. No parent19 completion until real API/lobby19b and independent gate.
  - Settled prerequisite19a: implement bounded multipart lobby protocol/chunker/atomic queue batch and pure client assembler (C6 resolution), then19b actual HTTP/live-lobby service. Concrete current full event measured68051bytes for128 valid64-ASCII names and117203bytes for128 valid64-four-byte names. Preserve existing caps and settings rather than closing healthy subscribers at supported sizes.
  - What to do / Must NOT do: Add backend/src/api/rooms.rs, ws/lobby.rs and backend/tests/lobby_api.rs. GET/POST rooms, ID/code admission endpoints, subscribe_lobby snapshots/counts/status/stakes/chip mode/password flag use registry and actor truth. Lobby updates contain public summaries only. Reject anonymous/CSRF-invalid mutations, do not reveal password hashes/private cards or substitute copied counts for active actor state.
  - Closes: GAP-3,GAP-5.
  - Parallelization: Wave4; depends16,18; blocks20,24,27,28; parallel23 once ready.
  - References: C-4,C-5,C-6; registry16/transport18; backend/tests/lobby_api.rs (new).
  - Acceptance criteria: two rooms show independent live counts/settings with one identity/DB service; locked rooms stay discoverable and password remains necessary via code.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test lobby_api creation_discovery_and_live_counts_follow_actor_state -- --exact --nocapture. Evidence E/task-19-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test lobby_api code_join_does_not_bypass_password_or_capacity -- --exact --nocapture. Evidence E/task-19-failure.log.
  - Commit: Y; feat(lobby): discover and join live public rooms.
  - Recommended task executor category: unspecified-high; coordinated REST and lobby stream surface.

- [ ] 20. Implement safe admin start, pause, resume, settings and ownership transfer
  - Final C2 review access resolved by actual durable independent deep-high gate APPROVE/HIGH/no findings,not a successful Oracle continuation. Own7focusedcases+consumer5 pass,all32hashes unchanged; current QA444backend/239frontend/allstrictgates pass. Historical inaccessible Oracle continuations remain INCONCLUSIVE. Product landed6e577bf/59bc8fb/bbc4342; separate evidence commit follows,no push/configuration change.
  - Access recovery: original C2 QA exhausted four automatic model attempts and could not resume. Explicit user Continue authorized bounded retry; new worker bg_24fd5ede executed current Clippy and later fixed its two test-only lints, demonstrating access restored. Historical blocked state is superseded, not an approval/configuration change. Initial Oracle WITHHOLD now names deferred-intent unpublished-revision progress defect; no landing approval.
  - [x] Task20c2 mechanical recovery only: preserved interrupted draft, relocated two crate docs and scoped rustfmt; current compiler runs79library+4realclosecases,formatpasses. Two immediate cases FAIL old-HTTP-join assertion; consumer NOTRUN,behavioralcompletion/independentgate/landingpending. See task20c2-recovery-compile.md. This is not C2 or parent20 approval.
  - [x] Task20c2 runtime proof recovered from original raw tool parts: corrected fixture passes80library+4realWS,standaloneconsumerall4scenarios/cleanup,and443backend/61suites. StrictClippyFAILS two new-test lints (132-linefunction,explicitmutexguarddrop); remainingformat/build/repeats/review/landingpending. See task20c2-recovered-qa.md. These are pre-lint-correction results,not final approval.
  - [x] Task20c2 bounded rebind-test lint cleanup: same-principal FIFO assertions and cleanup unchanged,onlytestfilechanged,other30hashesunchanged;exact1/adjacent11/strictClippy/fmt/alltargetbuild pass. LSPtimeoutUNVERIFIED. See task20c2-rebind-lint-fix.md. Not finalC2approval.
  - [x] Task20c2 independent final gate: actualdeep-highreplacementAPPROVE/HIGH/no findings,own5wire+exactnative1+exactrebind1+consumer5,all32hashes/index/configpreserved. BothP1findingsresolved; no claimoffinalOraclecontinuation/DBdurability/fullTask20completion. See task20c2-gate-final.md.
  - [x] Task20c2 intentional closure approved and product landed:6e577bf(core27),59bc8fb(integration4),bbc4342(consumer1); parent independently verified log/product-clean status/all13newRustpathsactuallytracked. All32approvedhashespreserved,indexempty. Final85focused/444backend/239frontend/consumer5/repeatedwire/strictgates and independentAPPROVE/HIGH pass;separateevidencereceiptcommit,no push. Parent20remainsopenforfailure-resume/wirecontrols. See task20c2-product-landing.md and task20c2-gate-final.md.
  - Ownership activation decomposition clarified by actual Oracle consultation: explicitly pull forward only generic between-hand release plus authenticated native self-departure/succession kernel; reject WouldOrphanRoom until21owns final-seat/30sempty policy. No dead transfer hook, client-selected successor, wireleave,mid-hand/disconnect/rebuy expansion. See task20c-ownership-boundary.md. Native kernel and prerequisite approved below; full21remainsopen.
  - [x] Task20c1 native at-rest self-departure/succession approved by Oracle: actualadmissionchronology,connected-first/held/seat-tie,persistentrole/exactbalance/circulation/fencerelease. Parentproved/fixedrecipient-expiry race withoutweakeningactor-fatalinvariants. Parent423backend/239frontend/allgates/realWSconsumer pass; independent12cases+consumer,APPROVE/HIGH. LSP unavailable. Nativeonly,notwireleave/full21/parent20completion; see task20c1-parent-gate.md and task20c1-review.md.
  - [x] Task20c0 generic RoomGame::release prerequisite approved by Oracle: exact between-hand balance,atomic live/pending/unknown rejection,retained NLHE object/result/button anchors andsolverownership; fake implements same contract. Parent411backend/239frontend/allgates/libraryconsumer pass; independent32direct/adjacentcases+consumer,APPROVE/High. LSP unavailable. No actor/native departure or full21completion; see task20c0-parent-gate.md and task20c0-review.md.
  - [x] Task20b2b nativeproduction preparation approved by Oracle: recovered10pathdraft uses existingjobs/singleworker/sharedleases and approvedactorfinalrecheck for automatic/custom/numeric updates. Parent64focused/402backend/239frontend,strictgates and actualHTTP+WSconsumer/teardown pass; independent14cases+consumer,APPROVE/High. LSP unavailable. No wire acceptance,transfer,close,failure-resume or actualDBgate completion; see task20b2b-parent-gate.md and task20b2b-review.md. Originalproducer output unavailable is recorded, not fabricated.
  - [x] Task20b2a guarded native actor replacement approved by Oracle: recovered14pathdraft completed with event-synchronized tests, prepared one-shot factory, sole-admin/pre-first-hand atomic settings/grant swap, cancellation/rejection guards and realWSconsumer. Parent396backend/239frontend/allgates/consumer pass; reviewer8settings+4internal+consumer,APPROVE/High. LSP unavailable. Access interruption and RED cleanup limits preserved in recovery notes. Production custom preparation and wire acceptance are still open; see task20b2a-parent-gate.md and task20b2a-review.md.
  - [x] Task20a pause/resume checkpoint independently approved by Oracle: parent read12Rust paths,383backend/239frontend tests,all-targetClippy,fmt,lockedbuild and actual authenticated WS/public-handle consumer pass; reviewer independently ran9admin cases,two exact stale-context/receipt cases and consumer,APPROVE/High. Rust LSP timed out. See task20a-parent-gate.md and task20a-review.md. Parent20remains open for settings,transfer,terminal close,wire acceptance and identical-outcome failure retry. Explicit user resume2026-10-23 supersedes historical Task19 pause receipts.
  - [x] Task20b1 settings-authority prerequisite approved by Oracle: actor owns running configuration, existing owner mutex publishes derived settings/seats/value, lobby replies own coherent settings/count/phase, handle reads are owned snapshots. Parent384backend/239frontend,gates and3publicconsumers pass; independent exactcoherence+49focusedcases+realconsumer,APPROVE/High. LSP unavailable. No settings-update path yet; see task20b1-parent-gate.md and task20b1-review.md.
  - What to do / Must NOT do: Add backend/src/ws/admin.rs and backend/tests/room_admin.rs; integrate only through actor commands. Apply C-4 creation-only settings restriction, two-ready-player start, queued pause/close after committed settlement, stable ownership transfer and persistence retry on resume. No unauthorized/mid-hand settings, forced chip confiscation or closure that drops an outcome.
  - Closes: GAP-3,GAP-5,GAP-6.
  - Parallelization: Wave4; depends17,19; blocks21,24,28; parallel23 once ready.
  - References: C-4,C-7,C-8; actor17 and lobby19; backend/tests/room_admin.rs (new).
  - Acceptance criteria: actual admin can manage defined lifecycle only; transfer is deterministic; failed persistence resume retries old outcome, not new hand.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test room_admin start_pause_and_ownership_transfer_are_deterministic -- --exact --nocapture. Evidence E/task-20-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test room_admin non_admin_mid_hand_edits_and_uncommitted_close_are_denied -- --exact --nocapture. Evidence E/task-20-failure.log.
  - Commit: Y; feat(rooms): constrain administration to safe actor transitions.
  - Recommended task executor category: deep-low; explicit lifecycle rules and tests settle behavior.

- [ ] 21. Handle joining, rebuying, leaving, disconnection and seat recovery
  - What to do / Must NOT do: Add backend/src/ws/membership.rs and backend/tests/player_lifecycle.rs. Implement C-4/C-7 next-hand admission, zero-stack between-hand rebuy, leave/fold versus all-in preservation,120s held seats, sit-out and same-session reconnect. Frozen participants survive departed membership for final stats. No automatic bankroll grants or mid-hand rebuy/identity conversion.
  - Closes: GAP-2,GAP-3,GAP-5,GAP-6.
  - Parallelization: Wave4; depends17,20; blocks22,24,35.
  - References: C-2,C-4,C-5,C-7,C-8; participant9/admin20; backend/tests/player_lifecycle.rs (new).
  - Acceptance criteria: paused time proves deadline and seat expiry; leaving/disconnecting never drops a registered frozen result or all-in entitlement; buy-in boundaries agree with room config.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test player_lifecycle reconnect_all_in_and_between_hand_rebuy_preserve_value -- --exact --nocapture. Evidence E/task-21-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test player_lifecycle foreign_seat_mid_hand_rebuy_and_expired_guest_recovery_are_denied -- --exact --nocapture. Evidence E/task-21-failure.log.
  - Commit: Y; feat(rooms): manage disconnects and frozen hand membership.
  - Recommended task executor category: deep-low; participant/time fixtures establish lifecycle decisions.

- [ ] 22. Gate finalized awards and the next hand on durable result commit
  - What to do / Must NOT do: Add backend/src/ws/settlement.rs and backend/tests/durable_gate.rs. Connect immutable outcome11 to writer13 with pending state and typed completion command; snapshots remain responsive while write pending. Apply exact C-8 retries, immediate permanent-error pause, admin retry and post-commit engine commit_outcome/result display/next-hand order. Never emit finalized winnings/completion, discard participant snapshot or start next hand before known commit success.
  - Closes: GAP-2,GAP-5,GAP-6.
  - Parallelization: Wave4; depends11,13,17,21; blocks23,24,33,36,40.
  - References: C-3,C-7,C-8; engine outcome11, repo13, actor17, membership21; backend/tests/durable_gate.rs (new); user's interrupted-flop requirement.
  - Acceptance criteria: before commit wire has settling/no awards/no next hand; after success result precedes next hand for all clients; lost ack retry applies once; retry exhaustion and permanent failure visibly pause. After repair, admin resume submits the identical paused HandId/hash/participant results, stores once, awards once and permits exactly one next hand; late failures cannot regress it.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test durable_gate committed_result_precedes_awards_and_next_hand_for_every_client -- --exact --nocapture; then cargo test --manifest-path backend/Cargo.toml --test durable_gate paused_outcome_resumes_after_storage_repair_without_double_counting -- --exact --nocapture. Each named invocation executes exactly one test. Evidence E/task-22-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test durable_gate failed_or_ambiguous_writes_cannot_publish_or_skip_settlement -- --exact --nocapture. Evidence E/task-22-failure.log.
  - Commit: Y; feat(rooms): require durable commit before completing a hand.
  - Recommended task executor category: deep-high; this cross-engine/actor/database ordering is the user's strongest invariant.

- [ ] 23. Add command retry identity, stale-state rejection and reconnect resynchronization
  - What to do / Must NOT do: Add backend/src/ws/dedup.rs and backend/tests/ws_reconciliation.rs. C-6 bounded ID/body-hash cache returns original ack before stale-turn checks; request_snapshot/subscribe always reauthorize; room incarnations/revisions reject stale state. Reconnect snapshot includes pending/committed settlement truth. No exactly-once transport claim, replay of cached private views to another principal or unlimited dedup growth.
  - Closes: GAP-1,GAP-5.
  - Parallelization: Wave4; depends18,22; blocks24,30; parallel19/20 if unfinished.
  - References: C-6,C-7,C-8; connection18 and gate22; backend/tests/ws_reconciliation.rs (new).
  - Acceptance criteria: duplicate same-body command mutates once and returns stable result; changed-body reuse/stale hand/expired room fails; cache TTL/size enforced; lost ack followed by fresh snapshot converges.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test ws_reconciliation lost_ack_duplicate_command_and_reconnect_converge -- --exact --nocapture. Evidence E/task-23-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test ws_reconciliation reused_id_foreign_identity_and_old_incarnation_are_rejected -- --exact --nocapture. Evidence E/task-23-failure.log.
  - Commit: Y; feat(ws): reconcile retries and reconnect from authorized state.
  - Recommended task executor category: deep-low; bounded sequence fixtures settle reconciliation.

- [ ] 24. Prove complete multiplayer, privacy and shared-database flows on real sockets
  - What to do / Must NOT do: Add backend/tests/multiplayer.rs and reusable backend/tests/support service/socket fixtures. Drive actual Axum REST/WS through full2-,3- and10-player hands, side pots, numeric/custom chips, joins/leaves, deadlines, adversarial auth and concurrent rooms. Capture outbound serialized JSON for each principal and committed DB rows; client UI hiding is not evidence. Fixtures are constructor-injected/private test support, not production routes or bots.
  - Closes: GAP-1,GAP-2,GAP-3,GAP-5,GAP-6.
  - Parallelization: Wave4; depends12,18,19,20,21,22,23; blocks35,39,40.
  - References: C-2 through C-8; all implemented Wave2-4 modules; backend/tests/multiplayer.rs (new).
  - Acceptance criteria: server and wire behavior agree with engine results; no cross-room/cross-principal card leak in normal/error/reconnect payloads; both identity modes and shared DB function under concurrent settlement.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test multiplayer real_socket_hands_and_concurrent_room_stats_are_consistent -- --exact --nocapture. Evidence E/task-24-happy.log plus E/task-24-wire.json.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test multiplayer adversarial_commands_reconnects_and_cross_room_views_do_not_leak -- --exact --nocapture. Evidence E/task-24-failure.log plus E/task-24-adversarial-wire.json.
  - Commit: Y; test(multiplayer): verify real socket gameplay and privacy boundaries.
  - Recommended task executor category: deep-low; real-surface integration tests are the deliverable.

- [x] 25. Implement exact frontend chip utilities and Rust/TypeScript parity fixtures
  - Delivered into MAIN atb926f472: approved17 chip paths match source,192 combined frontend tests plus2 actual Chromium worker cases pass; earlier isolated-delivery notes below are historical. No work outside MAIN.
  - Verification receipt: independent audit APPROVE at 2cf34c8; parent read all seventeen owned paths and reran 191 frontend tests including real Rust fixture regeneration, default lint, typecheck, build and two real Chromium worker cases. TypeScript LSP unavailable with prior install decline. Verified in isolated worktree; ROOT integration remains separate.
  - Delivery recovery: Wave1 holds the first approved five-path utility patch staged after a cherry-pick committer-identity failure. Retain those exact incoming paths, finish the interrupted pick with process-local Atlas identity, then replay the remaining six commits; ROOT remains at 8e133c1 until combined gates pass.
  - Integration recovery verified by read-only worker: Wave1 already contains all7 approved patches ataf9aebb73e5571b58d916834762da7c53de00bb5 with identical17-path source content;86 chip cases and Rust fixture exporter pass. Do not replay patches. Broader combined QA and main delivery remain pending.
  - What to do / Must NOT do: Add frontend/src/utils/{money,chips,change}.ts and chips.test.ts. Parse/format bigint amounts, automatic playable distributions, custom minimum-chip selection and manual debit/change previews within C-2 bounds. Rust exports golden chip fixtures as part of6/4; consume them and independent [1,3,4] counterexamples. Run expensive custom preview/cache in a bounded Web Worker and avoid rebuilding on every slider move. No floating balances, unbounded DP or browser preview used as authority.
  - Closes: GAP-2,GAP-4,GAP-8.
  - Parallelization: Wave5; depends4,6; blocks28,31,32,39; parallel26/30 when ready.
  - References: C-2,C-6,C-9; task6 algorithms and task4 string wire/schema fixtures; frontend/src/utils/chips.test.ts (new).
  - Acceptance criteria: every shared fixture agrees exactly; count/value sums and optimum match Rust; generated schema validators reject malformed wire before store mutation.
  - QA happy: npm --prefix frontend run test -- src/utils/chips.test.ts -t "Rust parity and optimal change". Evidence E/task-25-happy.log.
  - QA failure: npm --prefix frontend run test -- src/utils/chips.test.ts -t "unsafe input and resource limits". Evidence E/task-25-failure.log.
  - Commit: Y; feat(client): implement exact chip arithmetic and parity fixtures.
  - Recommended task executor category: deep-low; shared fixtures and bounded algorithm tests settle frontend arithmetic.

- [~] 26. Build the accessible application shell and session-based landing flows
  - [blocked] Current visual-engineering executor failed to start twice (full task bg_5074f9e1 and bounded primitives retry bg_8456991d), without producing source: ProviderModelNotFoundError for opencode/gpt-5-nano. The required visual route is unavailable; no substitute backend/general-model UI implementation or fabricated UI completion. Continue dependency-ready backend work; retry UI when the execution route is available, without modifying tool configuration.
  - Resumed: task15 is approved and integrated; frontend exploration confirms only the foundation entry exists, with no completed UI from historical worker timeouts. Execute design/primitives then real session entry in MAIN, excluding generated protocol/chip utilities. Historical tooling blocker is no longer treated as product completion or an owner-input dependency.
  - What to do / Must NOT do: Add frontend/src/pages/{Landing,Login,Register}.tsx, components/AppShell.tsx, hooks/useAuth.ts, stores/auth.ts and typed REST client/router. Implement bootstrap CSRF, register/login/guest/logout, session restore, safe error/loading states and identity badges. Use cookies and in-memory CSRF, not credential localStorage. Do not show authenticated pages before session resolution or change identity while seated. All user-visible strings/comments are English.
  - Closes: GAP-3,GAP-4.
  - Parallelization: Wave5; depends15; blocks27,28,29,30; parallel25.
  - References: C-5,C-9; real endpoints15; generated DTOs4; frontend/src/pages/Landing.test.tsx (new).
  - Acceptance criteria: keyboard and touch can reach all three entry flows; refresh preserves registered/valid guest identity; wrong credentials are actionable without leaking account existence.
  - QA happy: npm --prefix frontend run test -- src/pages/Landing.test.tsx -t "registered and guest entry restore sessions". Evidence E/task-26-happy.log.
  - QA failure: npm --prefix frontend run test -- src/pages/Landing.test.tsx -t "failed authentication and expiry recover safely". Evidence E/task-26-failure.log.
  - Commit: Y; feat(ui): add accessible registered and guest entry flows.
  - Recommended task executor category: visual-engineering; interactive shell, form UX and accessibility.

- [ ] 27. Build the live server hub, protected-code join and profile statistics
  - What to do / Must NOT do: Add frontend/src/pages/{Lobby,Profile}.tsx, components/{LobbyList,JoinRoomDialog,StatsPanel}.tsx. Render live counts/stakes/status/chip mode/locked badge, direct code join/password prompt, create-room navigation and own lifetime stats. Guests get explicit nonpersistent-stat messaging, not fake zeros masquerading as history. Empty/offline/full/password-error states must be useful; do not put passwords in URLs or cache stale counts as truth.
  - Closes: GAP-3,GAP-4,GAP-6.
  - Parallelization: Wave5; depends15,19,26; blocks34,35; parallel25/28/29/30 when ready.
  - References: C-4,C-5,C-6,C-8,C-9; lobby19 and stats15; frontend/src/pages/Lobby.test.tsx (new).
  - Acceptance criteria: list updates without refresh, joining follows real admission result, profile formats exact counters/net amounts and handles zero showdown denominator.
  - QA happy: npm --prefix frontend run test -- src/pages/Lobby.test.tsx -t "live rooms code join and lifetime stats". Evidence E/task-27-happy.log.
  - QA failure: npm --prefix frontend run test -- src/pages/Lobby.test.tsx -t "wrong password full room offline and guest stats". Evidence E/task-27-failure.log.
  - Commit: Y; feat(ui): browse live rooms and view lifetime statistics.
  - Recommended task executor category: visual-engineering; discovery, dialog and profile experiences.

- [ ] 28. Build room creation and validated automatic/custom chip configuration
  - What to do / Must NOT do: Add frontend/src/pages/CreateRoom.tsx, components/{RoomSettingsForm,ChipConfigurationEditor}.tsx. Include every C-4 setting and C-2 inventory preview. Automatic offers min/max/starting buy-in; custom exact counts calculate total and fix all three amounts, preserving denomination1 (zero count allowed). Explain caps/errors and visuals-disabled numeric mode. Existing-room edits enforce the same pre-first-hand/admin-only policy. Do not silently round invalid totals or pretend variable custom buy-in is supported.
  - Closes: GAP-2,GAP-3,GAP-4.
  - Parallelization: Wave5; depends6,19,20,25,26; blocks34,35; parallel27/29/30.
  - References: C-2,C-4,C-9; server validation6/16, admin20; frontend/src/pages/CreateRoom.test.tsx (new).
  - Acceptance criteria: valid payloads produce correct rooms; UI and server validations agree for seats/blinds/timer/ranges/custom values; responsive controls remain touch-friendly.
  - QA happy: npm --prefix frontend run test -- src/pages/CreateRoom.test.tsx -t "automatic and fixed custom rooms match server contracts". Evidence E/task-28-happy.log.
  - QA failure: npm --prefix frontend run test -- src/pages/CreateRoom.test.tsx -t "invalid denominations ranges and unauthorized edits are blocked". Evidence E/task-28-failure.log.
  - Commit: Y; feat(ui): configure rooms and exact starting chip inventories.
  - Recommended task executor category: visual-engineering; complex validated settings UX.

- [ ] 29. Build felt table, accessible cards, seats, board and pot presentation
  - What to do / Must NOT do: Add frontend/src/pages/Table.tsx and components/{PokerTable,PlayerSeat,Card,Board,PotDisplay}.tsx. Desktop felt/ring and mobile compact felt/seat-list layouts support2-10 stable seat identities, local-seat orientation, dealer/blinds, public commitments/pots and numeric balances. Render only own cards/approved reveals from safe DTOs, otherwise card backs. Build original CSS/SVG assets or clearly attributed compatible assets; no unapproved scraped art. No new help/tutorial/chat/spectator surface.
  - Closes: GAP-1,GAP-4.
  - Parallelization: Wave5; depends12,26; blocks31,33,34; parallel27/28/30.
  - References: C-3,C-6,C-9; safe projection12; frontend/src/components/PokerTable.test.tsx (new); worker must load frontend and visual-qa skills.
  - Acceptance criteria: correct seat/button/board/pot semantics at2/6/10 players; hidden-card data is absent rather than CSS-hidden; accessible labels and skeleton/offline states exist.
  - QA happy: npm --prefix frontend run test -- src/components/PokerTable.test.tsx -t "two six and ten seats render public state correctly". Evidence E/task-29-happy.log plus E/task-29-desktop.png.
  - QA failure: npm --prefix frontend run test -- src/components/PokerTable.test.tsx -t "unrevealed opponents have no card data in DOM". Evidence E/task-29-failure.log.
  - Commit: Y; feat(ui): render responsive felt tables and safe card views.
  - Recommended task executor category: visual-engineering; high-fidelity table layout and card/seat semantics.

- [ ] 30. Implement the validated WebSocket client and authoritative Zustand store
  - What to do / Must NOT do: Add frontend/src/hooks/{useWebSocket,useGameState}.ts and stores/game.ts. Same-origin WS/hello/CSRF, generated runtime validation, snapshot revisions/incarnations, pending command UUIDs, reconnect backoff with jitter capped10s, fresh resubscription, typed rejection and session expiry. Keep canonical balances separate from pending animation/control state; close old connection on identity change. Do not blindly resend a pending wager with a new UUID or invent completion from optimistic state.
  - Closes: GAP-1,GAP-4,GAP-5,GAP-6.
  - Parallelization: Wave5; depends4,18,23,26; blocks31,32,33,35; parallel25/27/28/29.
  - References: C-5,C-6,C-8,C-9; WS18 and reconciliation23; frontend/src/stores/game.test.ts (new).
  - Acceptance criteria: mocked then real messages converge after lost ack/reconnect; duplicate/out-of-order/malformed snapshots cannot regress state or credit chips; pending ID survives reconnect only for its original action context.
  - QA happy: npm --prefix frontend run test -- src/stores/game.test.ts -t "lost ack reconnect and pending commands converge". Evidence E/task-30-happy.log.
  - QA failure: npm --prefix frontend run test -- src/stores/game.test.ts -t "malformed stale and foreign incarnation messages are rejected". Evidence E/task-30-failure.log.
  - Commit: Y; feat(client): reconcile websocket snapshots and command acknowledgements.
  - Recommended task executor category: deep-low; explicit sequence fixtures and protocol schemas settle client state.

- [ ] 31. Build layered chip stacks, tray selection and exact change previews
  - What to do / Must NOT do: Add frontend/src/components/{Chip,ChipStack,ChipTray,ChipPaymentPreview}.tsx. High-fidelity layered chips with denomination labels/colors, exact count text and bounded glyph rendering; clickable/touch/keyboard counts construct payment selections and distinguish bank change from spend. Numeric mode omits tray/glyphs while retaining amounts. Animations consume movement IDs and support reduced motion; never modify store balances on animation completion.
  - Closes: GAP-2,GAP-4.
  - Parallelization: Wave6; depends25,29,30; blocks32,34; parallel36.
  - References: C-2,C-6,C-9; arithmetic25/table29/store30; frontend/src/components/ChipTray.test.tsx (new); frontend/visual-qa skills for worker.
  - Acceptance criteria: manual selection respects inventory/counts, displays oversized-payment refund, large counts are exact but not unbounded DOM, and numeric mode behaves equivalently.
  - QA happy: npm --prefix frontend run test -- src/components/ChipTray.test.tsx -t "manual chips and exact bank change preview". Evidence E/task-31-happy.log plus E/task-31-chip-tray.png.
  - QA failure: npm --prefix frontend run test -- src/components/ChipTray.test.tsx -t "overselection animation replay and numeric mode cannot change value". Evidence E/task-31-failure.log.
  - Commit: Y; feat(ui): add interactive chip trays and value-safe animations.
  - Recommended task executor category: visual-engineering; visual chips plus tactile/accessible selection.

- [ ] 32. Build exact manual/automatic bet and raise controls
  - What to do / Must NOT do: Add frontend/src/components/{BetModal,BetAmountInput,BetSlider}.tsx. Bigint amount entry, legal total-street slider, manual tray integration and all-in; explicitly show 'raise to' and 'additional chips' separately. Handle incomplete-all-in legal bounds, payment overage/change and server rejection. Pending submit disables duplicate actions; no amount float rounding, client-only legality or auto-all-in when not a legal action.
  - Closes: GAP-2,GAP-4,GAP-5.
  - Parallelization: Wave6; depends25,30,31; blocks33,34,35; parallel36.
  - References: C-2,C-3,C-6,C-9; legal engine10, utilities25/store30/tray31; frontend/src/components/BetModal.test.tsx (new).
  - Acceptance criteria: input/slider/chip choices agree with server debit; min raise, short all-in and current commitment boundaries are correct; invalid/error/pending states are actionable and keyboard usable.
  - QA happy: npm --prefix frontend run test -- src/components/BetModal.test.tsx -t "manual slider and raise-to amounts produce exact commands". Evidence E/task-32-happy.log.
  - QA failure: npm --prefix frontend run test -- src/components/BetModal.test.tsx -t "invalid short raise and duplicate submit are prevented". Evidence E/task-32-failure.log.
  - Commit: Y; feat(ui): submit precise manual and automatic wagers.
  - Recommended task executor category: visual-engineering; touch/keyboard betting interaction with explicit math labels.

- [ ] 33. Connect action buttons, authoritative timers, results and administration banners
  - What to do / Must NOT do: Add frontend/src/components/{ActionControls,TurnTimer,HandResult,ConnectionBanner,AdminControls}.tsx. Render legal Fold/Check/Call/Bet/Raise/All-in only for acting principal; clock offset/monotonic display, sit-out/rebuy/leave/admin flows, pending settlement and persistence-failure retry messaging. Committed results drive awards and next-hand animation, not a client timer. No automatic client fold, false saved-stat toast or raw DB error disclosure.
  - Closes: GAP-3,GAP-4,GAP-5,GAP-6.
  - Parallelization: Wave6; depends22,29,30,32; blocks34,35; parallel36.
  - References: C-4,C-6,C-7,C-8,C-9; server gate22 and canonical store30; frontend/src/components/ActionControls.test.tsx (new).
  - Acceptance criteria: correct controls across active/all-in/folded/sit-out/pending/reconnect phases; no award/completed UI before commit, admin failure retry stays on same hand.
  - QA happy: npm --prefix frontend run test -- src/components/ActionControls.test.tsx -t "legal actions timers and committed awards follow server state". Evidence E/task-33-happy.log.
  - QA failure: npm --prefix frontend run test -- src/components/ActionControls.test.tsx -t "non_actor stale clock and uncommitted settlement cannot trigger actions". Evidence E/task-33-failure.log.
  - Commit: Y; feat(ui): connect server actions timers and durable hand results.
  - Recommended task executor category: visual-engineering; clear phase, error and admin interaction states.

- [ ] 34. Verify and repair responsive, keyboard and visual quality on real pages
  - What to do / Must NOT do: Add e2e/responsive.spec.ts and component accessibility assertions; inspect actual landing/hub/creator/profile/table/bet surfaces at every C-9 viewport,200% zoom and orientation change mid-hand. Capture paired light/dark phone/desktop, all10 seats, long labels, max chip counts, reduced motion and reconnect overlays. Repair clipping/contrast/focus/hitboxes in owning components through lead integration. Never accept screenshot existence, grep or desktop-only inspection as visual QA.
  - Closes: GAP-4,GAP-8.
  - Parallelization: Wave6; depends27,28,29,31,32,33; blocks35,39; parallel36.
  - References: C-9; frontend/visual-qa/playwright skills REQUIRED for execution; e2e/responsive.spec.ts (new); implemented pages26-33.
  - Acceptance criteria: no horizontal overflow or obscured essential control, >=44px touch targets, visible keyboard focus and usable10-seat portrait layout; itemized PASS/FAIL visual checklist with evidence, fixes retested.
  - QA happy: npm --prefix frontend run test:e2e -- responsive.spec.ts --grep "viewport theme keyboard and touch matrix". Evidence E/task-34-happy.log and E/task-34-*.png.
  - QA failure: npm --prefix frontend run test:e2e -- responsive.spec.ts --grep "long labels zoom rotation and overlays remain usable". Evidence E/task-34-failure.log and E/task-34-stress-*.png.
  - Commit: Y; fix(ui): verify responsive and accessible poker interactions.
  - Recommended task executor category: visual-engineering; real-surface visual evaluation and responsive repairs.

- [ ] 35. Verify registered/guest multiplayer flows in independent browser contexts
  - What to do / Must NOT do: Add e2e/{multiplayer,reconnect}.spec.ts and private fixture helpers. Drive real server/browser login/guest/create/code+password join, manual and numeric bets, side-pot hand completion, profile updates, offline/reconnect and admin pause/resume. Use independent contexts with separate cookies; record WS/network payloads and rendered balances. Scripted QA participants are test clients, not shipped AI/bot logic; no production debug routes or screenshot-only success.
  - Closes: GAP-1,GAP-2,GAP-3,GAP-4,GAP-5,GAP-6.
  - Parallelization: Wave6; depends21,24,27,28,30,32,33,34; blocks37,39; parallel36.
  - References: C-4 through C-9; real-socket fixtures24, UI26-34; e2e specs (new); playwright/browser skill REQUIRED for actual interaction.
  - Acceptance criteria: multiple browsers agree with server/DB after committed hand; correct own-card entitlement, guest no saved stats, password/error behavior and reconnect recovery without duplicated action.
  - QA happy: npm --prefix frontend run test:e2e -- multiplayer.spec.ts --grep "registered guest numeric and custom hands complete". Evidence E/task-35-happy.log plus E/task-35-happy-trace.zip.
  - QA failure: npm --prefix frontend run test:e2e -- reconnect.spec.ts --grep "offline lost acknowledgement and forged action recover safely". Evidence E/task-35-failure.log plus E/task-35-failure-trace.zip.
  - Commit: Y; test(e2e): exercise multiplayer browser identity and reconnect flows.
  - Recommended task executor category: deep-low; observable browser/server/database assertions are central.

- [ ] 36. Add bounded observability, health and graceful shutdown behavior
  - What to do / Must NOT do: Add backend/src/{config,observability,shutdown}.rs, api/health.rs and backend/tests/shutdown.rs. Structured redacted tracing, queue/retry/ack/settlement metrics, typed operational errors, startup PUBLIC_URL validation, readiness/liveness and C-8 drain semantics. Refuse new hands/rooms during drain; preserve finished outcomes without flushing unfinished bets. No secret/raw-state logs, misleading readiness or waiting forever on storage.
  - Closes: GAP-5,GAP-6,GAP-7,GAP-8.
  - Parallelization: Wave6; depends17,22; blocks37,40; parallel31-35 on disjoint files.
  - References: C-5,C-6,C-8,C-10; actor17/gate22; backend/tests/shutdown.rs (new).
  - Acceptance criteria: healthy/unready transitions accurate; shutdown commits completed pending outcomes when DB works, exits within30s bound on failure, leaves unfinished hand absent; log fixtures contain no password/token/private card.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test shutdown completed_settlements_drain_before_bounded_shutdown -- --exact --nocapture. Evidence E/task-36-happy.log.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test shutdown failed_storage_and_unfinished_hands_do_not_create_results -- --exact --nocapture. Evidence E/task-36-failure.log plus E/task-36-redacted-logs.json.
  - Commit: Y; feat(ops): expose safe health metrics and durable shutdown.
  - Recommended task executor category: deep-low; lifecycle/log fixtures determine operational correctness.

- [ ] 37. Build production images, static hosting and a safe SQLite backup utility
  - What to do / Must NOT do: Add backend/Dockerfile, frontend/Dockerfile, .dockerignore files, backend/src/bin/openholdem-backup.rs and deploy/check-images.mjs. Multi-stage locked Rust/Node builds, minimal runtime, non-root backend, Caddy static frontend and backup CLI using SQLx VACUUM INTO with refusal to overwrite. Backend executable is openholdem-server; backup executable openholdem-backup. Verify compatible linked SQLite version in built image. No compiler/Node frontend runtime, vite preview production server, embedded secrets or main-db-only live-copy backup.
  - Closes: GAP-6,GAP-7,GAP-8.
  - Parallelization: Wave7; depends35,36; blocks38,39.
  - References: C-1,C-8,C-10,C-11; real application35/36; SQLite backup documentation; deploy/check-images.mjs (new).
  - Acceptance criteria: docker build -t openholdem-backend:qa backend and docker build -t openholdem-frontend:qa frontend succeed from clean locked contexts; runtime identity/config/assets/backup behavior verified through real containers.
  - QA happy: node deploy/check-images.mjs --case smoke --evidence-dir E/task-37-images; starts disposable network/volume and verifies both real images serve expected health/assets and a consistent backup. Evidence E/task-37-happy.log plus image inspection JSON.
  - QA failure: node deploy/check-images.mjs --case runtime-security --evidence-dir E/task-37-images; non-root backend, missing/unwritable DB fails startup, existing backup is not overwritten, no leaked secrets. Evidence E/task-37-failure.log.
  - Commit: Y; build(docker): package production services and consistent backups.
  - Recommended task executor category: unspecified-high; coordinated images and runtime utility.

- [ ] 38. Deliver Compose, same-origin proxy, persistent volume and restore verification
  - What to do / Must NOT do: Add docker-compose.yml, deploy/Caddyfile, .env.example and deploy/check-compose.mjs. Wire one named local SQLite directory volume, backend health/non-root ownership, frontend history fallback excluding API/WS, Origin/public URL, local/LAN HTTP and public-domain TLS paths, proxy upgrades/timeouts. The test helper uses isolated project openholdem-qa and port51880, creates real accounts/completed hand, recreates containers retaining volume, backs up/restores with the37 CLI. Do not expose backend directly or destroy operator volumes.
  - Closes: GAP-3,GAP-5,GAP-6,GAP-7.
  - Parallelization: Wave7; depends5,37; blocks39,40,41.
  - References: C-5,C-6,C-8,C-10; image/backup37; deploy/check-compose.mjs (new); user one-server/shared-DB decision.
  - Acceptance criteria: docker compose config succeeds; documented single command starts healthy app; API/WS are proxied correctly and SPA deep links do not swallow API errors; DB and both sidecars are under the inspected named volume path.
  - QA happy: node deploy/check-compose.mjs --case recreate-persistence --evidence-dir E/task-38-compose; accounts/results/stats survive actual container removal/recreation and backup restore. Evidence E/task-38-happy.log plus E/task-38-compose/mounts.json.
  - QA failure: node deploy/check-compose.mjs --case routing-origin-and-backup-failures --evidence-dir E/task-38-compose; bad origin, API404-vs-SPA, unwritable mount and refused invalid restore are detected. Evidence E/task-38-failure.log.
  - Commit: Y; build(deploy): host same-origin poker with durable SQLite storage.
  - Recommended task executor category: deep-low; real deployment, origin and persistence observations settle configuration.

- [ ] 39. Add reproducible GitHub Actions lint, test, contract and container checks
  - What to do / Must NOT do: Add .github/workflows/ci.yml and deploy/check-ci.mjs plus deterministic contract drift checks and artifact collection. Pin official action revisions/toolchains, minimum permissions and lockfile installs; run Rust fmt/clippy/unit/property/integration, frontend lint/typecheck/Vitest/build, DTO/schema regenerate-and-diff, browser concurrency smoke and image build. SQLx runtime-typed parameterized queries must not require an undeclared build-time live database. No tests with continue-on-error or dropped failing/zero-test status; full600s load remains the separate release gate.
  - Closes: GAP-7,GAP-8.
  - Parallelization: Wave7; depends24,25,34,35,37,38; blocks41,42; parallel40.
  - References: C-1,C-11; test commands1-38; frontend/generated contracts4; .github/workflows/ci.yml (new); worker must consult current official GitHub Actions docs.
  - Acceptance criteria: local equivalents cargo fmt --manifest-path backend/Cargo.toml --check; cargo clippy --manifest-path backend/Cargo.toml --all-targets -- -D warnings; cargo test --manifest-path backend/Cargo.toml; npm --prefix frontend run lint; npm --prefix frontend run typecheck; npm --prefix frontend run test; npm --prefix frontend run build all succeed and artifacts expose executed assertions.
  - QA happy: node deploy/check-ci.mjs --case clean-contract-and-test-gates --evidence-dir E/task-39-ci; implement helper to run same actual commands and validate workflow syntax/pins. Evidence E/task-39-happy.log.
  - QA failure: node deploy/check-ci.mjs --case generated-drift-and-failing-test --evidence-dir E/task-39-ci; disposable copy modifies generated DTO and injects failing assertion, each must produce nonzero without touching working sources. Evidence E/task-39-failure.log.
  - Commit: Y; ci: enforce formatting contracts tests and production builds.
  - Recommended task executor category: quick; mechanical CI wiring over established commands.

- [ ] 40. Prove 100-player capacity and kill/restart completed-hand durability
  - What to do / Must NOT do: Add backend/examples/load.rs, backend/tests/crash_durability.rs, deploy/compose.qa.yml and extend check-compose.mjs. Disposable fixtures seed only an isolated QA DB and registered session hashes; no production auth/seed bypass. Real release-container load runs both100-player shapes at C-10 thresholds and records exact hardware/images/SQLite/latencies/retries/memory. Kill backend with SIGKILL during H2 flop after H1 was acknowledged committed, restart against SAME volume, compare every account/result to H1 baseline and prove H2 absent. Also inject transaction interruption before commit and lost acknowledgement after commit; never justify a failure by silently relaxing100 players or durability.
  - Closes: GAP-5,GAP-6,GAP-7.
  - Parallelization: Wave7; depends13,22,24,36,38; blocks41,42; parallel39.
  - References: C-6,C-7,C-8,C-10; user's previous-completed/unfinished-flop distinction; repository13/gate22 and Compose38; planned load/crash files.
  - Acceptance criteria: both full load reports meet all predeclared thresholds, stats recompute exactly from completed registered results, all queues/caches stay bounded; integrity_check=ok and H1 survives while H2 has no marker/results/aggregate effects. If host or benchmark cannot run, BLOCK release capacity claim rather than substitute a smoke test.
  - QA happy: cargo run --release --manifest-path backend/Cargo.toml --example load -- --prepare-fixtures --fixture-dir E/task-40-load-db; start isolated QA Compose profile on localhost:18080 using those disposable fixtures. Then cargo run --release --manifest-path backend/Cargo.toml --example load -- --url http://localhost:18080 --fixture-dir E/task-40-load-db --players 100 --tables 10 --seats 10 --warmup 60 --duration 600 --output E/task-40-ten-tables.json; repeat with --tables 50 --seats 2 and a fresh QA DB/output E/task-40-heads-up.json. Evidence E/task-40-happy.log plus hardware/process/DB reports.
  - QA failure: node deploy/check-compose.mjs --case interrupted-hand-restart --evidence-dir E/task-40-crash; then cargo test --manifest-path backend/Cargo.toml --test crash_durability transaction_kill_boundaries_and_lost_commit_ack_are_safe -- --exact --nocapture. Evidence E/task-40-failure.log plus E/task-40-crash/before-after-stats.json and integrity report.
  - Commit: Y; test(release): verify one hundred players and durable restart boundaries.
  - Recommended task executor category: deep-low; reproducible load and process-kill evidence determine acceptance.

- [ ] 41. Document setup, rules, contracts, chip math, durability and operator recovery
  - What to do / Must NOT do: Add README.md and docs/{architecture,rules,protocol,operations,extending}.md. English local/LAN/public TLS setup, all settings/custom fixed buy-in, auth/REST/WS examples/generated schemas, legal raise/side-pot/odd-chip/auto-show rules, guest/session/reconnect/admin policies, exact completed-vs-interrupted persistence, failure-pause/resume, backup/restore and down -v warning. Explain trait extension and virtual-bank inventory, evidence-backed100 capacity with reference-host caveat, linked SQLite patch, and remaining legal-license choice without inventing terms. Examples must match actual built contracts and demonstrated commands.
  - Closes: GAP-1,GAP-2,GAP-3,GAP-5,GAP-6,GAP-7,GAP-8.
  - Parallelization: Wave7; depends38,39,40; blocks42.
  - References: C-1 through C-11; generated DTO4, chip6, actor/gate17/22, actual deploy38/load40 evidence; user English/public release requirements.
  - Acceptance criteria: agent follows README from disposable checkout to real playable browser; every documented API/WS example validates against generated schema; no unverified scale/legal/security guarantee or stale command.
  - QA happy: node deploy/check-docs.mjs --case setup-and-protocol-examples --evidence-dir E/task-41-docs; create helper executing actual documented commands against isolated Compose and validating JSON examples. Evidence E/task-41-happy.log.
  - QA failure: node deploy/check-docs.mjs --case invalid-examples-and-destructive-warnings --evidence-dir E/task-41-docs; disposable mutated example is rejected, unsupported guest/history/restart claims are absent and destructive-volume warning is present. Evidence E/task-41-failure.log.
  - Commit: Y; docs: explain hosting poker contracts and durable statistics.
  - Recommended task executor category: writing; complete evidence-backed operator/contributor documentation.

- [ ] 42. Prove plugin independence and perform a clean public-release rehearsal
  - What to do / Must NOT do: Add backend/tests/plugin_adapter.rs and e2e/release.spec.ts; complete extension doc examples from41. Register a fake non-NLHE test engine/typed adapter with the same actor/connection/result interfaces, proving no poker rules in generic orchestration. From a clean disposable checkout install/build/run default deployment and complete registered+guest browser hand. Check no secrets, build artifacts, local DB/session fixtures, test routes or private card exports are in deliverable files. Do not ship a second game, bot adapter, fabricated license or claim native/high-accuracy reviews ran.
  - Closes: GAP-1,GAP-3,GAP-7,GAP-8.
  - Parallelization: Wave7; depends3,4,39,40,41; blocks final verification.
  - References: C-1,C-3,C-10,C-11; generic contract3/protocol4, completed docs41 and all release evidence; backend/tests/plugin_adapter.rs/e2e/release.spec.ts (new).
  - Acceptance criteria: generic actor test accepts fake typed actions/view/outcome; clean clone rehearses README without developer machine assumptions; no leaked credential/fixture/private-state file or product-scope addition.
  - QA happy: cargo test --manifest-path backend/Cargo.toml --test plugin_adapter non_nlhe_adapter_runs_without_orchestration_changes -- --exact --nocapture; npm --prefix frontend run test:e2e -- release.spec.ts --grep "clean checkout hosts a registered and guest hand". Evidence E/task-42-happy.log and release trace.
  - QA failure: cargo test --manifest-path backend/Cargo.toml --test plugin_adapter malformed_plugin_action_and_private_view_are_rejected -- --exact --nocapture; node deploy/check-docs.mjs --case release-secrets-and-scope --evidence-dir E/task-42-release. Evidence E/task-42-failure.log.
  - Commit: Y; test(release): rehearse clean hosting and engine extension boundaries.
  - Recommended task executor category: deep-low; generic adapter plus actual release rehearsal is settled through tests.

- [x] 43. Consolidate into MAIN and retire HostedPoker-wt under the user's single-checkout override
  - Consolidation complete atb926f472007a6486f7f56c165a3ebf40ce857a2f: latest15fix/16/17/25 active in MAIN;2174 original files SHA256-preserved under ignored .omo/evidence/worktree-consolidation, all branches/commits retained,237 Rust+7docs/192 frontend/2 Chromium cases pass. Parent reran34 MAIN integration tests and typecheck.
  - Owner closeout: user confirms the old sibling branch has been cleared and this task is done. The earlier Windows recycling failure is historical; no further sibling deletion or work is required or authorized. Continue development only in MAIN.

- [x] 44. Verify and repair registered WebSocket idle-activity renewal
  - Landed atomic commits:a3479cf metadata-only maintenance classification and963629a bounded socket renewal with complete idle/storage/rotation regression target. No uncommitted Task44 product draft remains.
  - Approved completion: real completed5000ms SQLite BUSY failure preserves only prior valid authority and responsive snapshots, failed writes do not renew deadlines, later activity recovers after unlock, expiry/revocation and fatal credential/invariant controls pass. Parent final325Rust+7docs,fmt/all-target Clippy/build and actual ephemeral HTTP/WS/SQLite driver pass; independent Oracle APPROVE. Native compiler fallback explicitly recorded for unavailable LSP. See task44-resumed.md, task19c44-parent-qa.md and task19c44-audit.md; older follow-up notes below are historical.
  - Parent review follow-up: initial9-file implementation and15 actual idle tests exist, but activity helper returns on AuthError::Unavailable and supervisor respond() globally fail-closes that error. Reproduce actual metadata-touch SQLITE_BUSY timeout while original lease still valid, then preserve C7 snapshot service without extending authority on failed maintenance; typed nonfatal session-maintenance storage path may be added narrowly, while credential mutation/invariant ambiguity remains fatal. Full review pending; no44 approval yet.
  - Parent source finding: connection read processes valid commands/Pongs without reauthenticating/touching the session; SessionLease::is_valid is read-only, while auth State::resolve/store::touch are the only registered idle-renewal path. Reproduce whether active registered sockets incorrectly expire12h after upgrade, then repair with a bounded coalesced per-connection renewal future using existing AuthService::authenticate on valid client activity. Keep DB touch off the command/snapshot critical path, preserve7d absolute and guest24h expiry, never resurrect revoked/expired tokens, no credential logging or new authority.
  - Scope: ws/connection.rs, handler.rs token retention and focused private activity helper/new idle tests only; no API/registry/lobby/module-export overlap with19b. All work MAIN/shared cache; strict gates and actual trusted-clock socket proof, including responsive snapshots while auth DB touch is blocked. Existing18 approval remains historical, final release cannot pass with44 unfinished.

- [x] 45. Drastically reduce MAIN generated disk footprint and prevent immediate regrowth
  - Completion receipt: disk-cleanup-result.md records 54282829524 to340382594 apparent bytes, 50491777024 bytes volume free-space gain, 4736 original non-cache files hash-checked without differences during cleanup, unchanged HEAD/index and a passing three-test lean-profile smoke. Parent recheck found only two transient continuation-state markers different; no source/data/archive differences. Shared .cargo/config.toml retains debug assertions and overflow checks. No full rebuild was needed for cleanup verification.
  - Pause build/source workers; report measured per-directory/cache/symbol/incremental sizes and free-space change, without traversing external/reparse targets. Preserve all current source/WIP/history/env/databases and the ignored worktree-consolidation archive with before/after checks.
  - Remove only verified generated MAIN Cargo targets and duplicate disposable outputs, not source or the sibling directory. Keep the single normal frontend dependency installation unless it is the meaningful bottleneck. Configure one shared MAIN Cargo target and low-disk dev/test profiles (debug symbols off, incremental off) using documented Cargo settings; preserve overflow/debug assertions and production release behavior.
  - Verify the profile with metadata/a tiny isolated no-dependency compiler smoke, not a huge immediate rebuild; provide measured before/after footprint and preservation receipt. Backend19c/44 resume only after this priority cleanup, with their partial code preserved and no completion claim inferred from cancellation.

## Final verification wave
> Runs in parallel after ALL todos. ALL must APPROVE. Surface results and wait for the user's explicit okay before declaring complete.
- [ ] F1. Plan compliance audit
  - Independent agent reads this exact plan and resulting changes, maps all42 implementation rows and C-1 through C-11 to code/evidence, checks forbidden scope and dirty-worktree preservation. Tool: read/search plus actual commands where claim verification needs execution; do not accept worker self-report. Happy: every IS row has real proof. Failure: omit/misbind a receipt in a disposable ledger and auditor detects missing proof. Evidence E/F1-compliance.md. APPROVE only if no unmet requirement; shortcomings become numbered implementation rows.
- [ ] F2. Code quality review
  - Independent agent inspects engine/actor/protocol/auth/DB/frontend/deploy and runs cargo fmt --check, clippy --all-targets -D warnings, all Rust tests, frontend lint/typecheck/test/build and contract drift gate. Audit privacy, exact math, bounded resources, SQL parameters, idempotency, logging and no shipped fixtures. Happy: real commands pass with nonzero tests. Failure: intentionally failing test/drift in disposable copy yields nonzero. Evidence E/F2-quality.md and logs. No grep-only approval.
- [ ] F3. Real manual QA
  - Agent drives actual release Compose in independent browser contexts, registered+guest password/code join, manual/numeric wagers, showdown, own stats, reconnect, admin pause and restart during a later hand. Use browser/playwright and visual-qa skills; inspect network frames and DB results as well as screens. Happy: phone/desktop light/dark full flow. Failure: wrong password, out-of-turn action, disconnect and interrupted-flop restart fail/recover as specified. Evidence E/F3-manual.md, screenshots, trace and before/after stats. Human intervention not required.
- [ ] F4. Ideal-state fidelity
  - Independent agent checks IS-1 through IS-8 one by one using Success criteria below and reproduced outputs: hidden-card wire capture, chip conservation, user/admin flows, visual matrix, retry/timer tests, crash durability and both100-player full benchmarks. Happy: every row proven on real delivered surface. Failure: any stale/partial/generated-only/below-target receipt is rejected. Evidence E/F4-fidelity.md. A shortfall creates new implementation rows and reruns affected QA; notes cannot waive the user's durability/100-player target.

## Commit strategy

- Executor must load git-master for every Git operation, verify branch/dirty state first and preserve unrelated user changes. Use a task-owned worktree for PR/branch work; no planner commits or product edits are authorized here.
- Use idiomatic English semantic messages. Each todo's Commit line names its atomic intent; split independent Rust/frontend/tooling changes where git-master requires it, never one giant release commit. Keep an implementation and its directly associated regression tests together. Lead serializes shared module/router/manifests/generated-file integration and runs checks before committing.
- No force push/history rewrite, external deployment, paid service signup, license assignment or merge without worker/session authorization. Documentation and lockfiles are deliverables; local SQLite data, session credentials, .env secrets, target/node_modules and QA fixtures are not.
- On a failed release gate commit the fix plus regression, repeat affected task and final checks, and preserve the failure evidence. All F1-F4 must APPROVE; worker presents results and waits for the user's explicit okay before declaring execution complete.

## Success criteria
> One row per IS row. The plan is complete only when every IS row has a delivering todo and a proving QA scenario; F4 checks the delivered behavior against these rows 1:1, and a shortfall becomes new `- [ ] N.` rows, never a note.
| IS | Delivering todo(s) | Proving QA scenario | Evidence |
| --- | --- | --- | --- |
| IS-1 | 3,7-12,18,24,29,35,42 | Exhaustive ranking, per-player short-all-in rules, side pots and all-recipient real wire privacy including reconnect/error/showdown | E/task-8-happy.log; E/task-10-happy.log; E/task-11-happy.log; E/task-24-adversarial-wire.json; E/F4-fidelity.md |
| IS-2 | 2,6,10,11,21,25,28,31,32,35 | Exact custom optimum/change, inventory conservation, numeric parity and browser raise-to/manual controls | E/task-6-happy.log; E/task-11-happy.log; E/task-25-happy.log; E/task-32-happy.log; E/task-35-happy-trace.zip |
| IS-3 | 14-16,19-21,26-28,35,38,42 | Registered/guest session entry, live lobby/counts/password/code admission, admin policy and own stats | E/task-15-happy.log; E/task-19-happy.log; E/task-20-failure.log; E/task-35-happy-trace.zip |
| IS-4 | 25-35 | Real viewport/theme/zoom/orientation/keyboard/touch matrix and manual/automatic action completion | E/task-34-happy.log; E/task-34-*.png; E/task-35-happy-trace.zip; E/F3-manual.md |
| IS-5 | 17,18,20-24,30,32,33,35,36 | Timer race/stale generation, session/slow-client limits, idempotent lost-ack retry and same-principal reconnect | E/task-17-failure.log; E/task-18-failure.log; E/task-23-happy.log; E/task-35-failure-trace.zip |
| IS-6 | 5,9,11,13,15,21,22,27,30,33,36-38,40,41 | Atomic frozen-participant aggregates, commit-before-completion, lost commit ack, previous H1 survives SIGKILL during H2 flop with H2 absent | E/task-13-happy.log; E/task-22-failure.log; E/task-40-crash/before-after-stats.json; E/task-40-failure.log |
| IS-7 | 5,13,16,18,36-42 | Real single-command Compose, named volume recreation/restore, shared DB, ten10-player and fifty heads-up600s measured loads | E/task-38-compose/mounts.json; E/task-38-happy.log; E/task-40-ten-tables.json; E/task-40-heads-up.json |
| IS-8 | 1-6,8,12,24,25,34,36-42 | Pinned English monorepo, schema drift rejection, real CI commands, docs-as-tested and generic fake-engine adapter/clean-checkout proof | E/task-39-failure.log; E/task-41-happy.log; E/task-42-happy.log; E/F1-compliance.md; E/F2-quality.md |
