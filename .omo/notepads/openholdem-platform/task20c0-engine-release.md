# Task20c0 Engine Release Evidence

2026-10-24. MAIN only: `C:\Users\leovo\Desktop\Programmieren\HostedPoker`.
Starting and final HEAD: `6b4aa9f`. Initial backend/product status clean;
pre-existing planning/notepad/browser metadata left untouched. No commit, staging,
push, worktree, dependency, manifest, profile, RUSTFLAGS or solver-algorithm change.
All Cargo work used the existing `backend/target` and existing lean profiles.

## Scope And Mechanism

Read the release contract, ownership-boundary decision, normative C-3/C-4/C-7/C-8,
actual RoomGame/NlheGame, state/set_seat, completion, view, seating, lifecycle,
chip admission/ownership APIs and the existing scoped tests before editing.
Current implementation searches (including optional impl generics/qualified
trait spelling) found only NlheGame and tests/support/actor_fake.rs.

RoomGame now requires synchronous `release(player) -> Result<SeatBalance, EngineError>`.
NlheGame exhaustively permits Waiting/committed ResultDisplay and rejects
Playing/Settling with HandInProgress before any lookup or mutation. Thus even an
undealt reservation cannot be released during someone else's unresolved hand.
At rest, unknown players return UnknownParticipant without mutation. A successful
release finds the stable seat, reads its current balance, calls existing atomic
`NlheState::set_seat(seat, None)`, and returns the exact balance. No reconstruction,
result clearing, hand erasure, balance normalization or solver operation occurs.
The non-poker fake implements equivalent lifecycle gating and exact removal.
The engine permits an empty roster; actor WouldOrphanRoom policy is not added.

## Commands And Results

All commands below ran through `rtk proxy`; Cargo gate timeouts were 600000ms.

- Baseline: `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test room_actor --test room_settings_updates --test runtime_rooms --test state_masking --test hand_lifecycle`, exit 0. Counts: 12 + 8 + 3 + 9 + 14 = 46 passed, zero failed/ignored/filtered.
- API RED, before trait/implementation edits: `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test room_release`, exit 101. Ten E0599 missing-release errors for NlheGame/FakeGame, zero tests executed. This is an API compile RED, not a runtime failing-test claim.
- First post-implementation run: same direct command, exit 101, 5 passed/4 failed. Automatic-physical test grants incorrectly used a narrower denomination set than the automatic solver. Fixed only the new fixture to use public ChipConfig::automatic/admit; no production fallback or solver change.
- Direct GREEN: same direct command, exit 0, 9 passed, zero failed/ignored/filtered.
- Full locked suite: `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml`, exit 0. 411 passed total: 404 executable tests plus 7 doctests; zero failed/ignored/filtered. Repeated on final source with `--quiet`, also exit 0 and the same counts. Main binary's existing zero-test group is not counted as executed coverage.
- Formatting: `rtk proxy cargo fmt --manifest-path backend/Cargo.toml -- --check`, final exit 0. Formatting corrections used apply_patch, not formatter writes.
- Clippy: `rtk proxy cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets -- -D warnings`, final exit 0. Earlier new-code warnings (const eligibility, empty assertion style, unused adapter binding, redundant method closure) were fixed without lint suppressions or old assertion changes.
- Build: `rtk proxy cargo build --locked --manifest-path backend/Cargo.toml`, final exit 0.
- Actual public consumer: `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_release_consumer`, final exit 0.
- Read-only whitespace check: diff --check through the prescribed GIT_MASTER/constructed-executable rtk proxy command, exit 0. Final backend status contains exactly the seven Rust paths below; HEAD remains unchanged.

## Direct Coverage

Nine tests cover pre-first-hand exact numeric/physical release, unchanged other
seats/views, next-hand exclusion/blinds, typed atomic unknown rejection, live
dealt and undealt rejection, pending outcome/participant/hash/view preservation,
blind-only all-in pending state with no current actor, committed exact balance
release retaining the complete view except its removed seat, retained last_result
across the next deal, engine-empty allowance and the non-poker generic contract.

The position proof uses the existing hand_lifecycle fixture: seats [0,2,5] first
have button 0 and BB 5; removal of seat 2 leaves [0,5], whose next BB must be 0
and button/SB 5. Public next actor and exact blind commitments prove this without
exposing engine internals or choosing arbitrary new rules.

Custom numeric/physical coverage prepares the existing SolverCache lease before
constructing the game on the synchronous test thread. After ordinary cache
eviction, release preserves nine residents and the build count; the same game
starts the next hand using its owned lease. Physical released balance is exactly
1990 with counts [0,2,496]. Game drop releases the evicted resident (9 -> 8).
No custom DP work occurs in an async actor, and no cache algorithm was changed.

## Actual Consumer Output And Cleanup

```text
physical=false released=1990 inventory=None; retained_result_players=3; prior_button=0 prior_BB=5 -> next_button_SB=5 next_BB=0; unknown/playing/pending rejected unchanged
owned game, grants, chip configuration and solver resources dropped
physical=true released=1990 inventory=Some([0, 3, 3, 4, 3]); retained_result_players=3; prior_button=0 prior_BB=5 -> next_button_SB=5 next_BB=0; unknown/playing/pending rejected unchanged
owned game, grants, chip configuration and solver resources dropped
```

The consumer constructs public NlheGame/RoomGame/ChipConfig/SeatGrant values,
executes error paths, plays folds to a real prepared outcome, uses its exact
trusted fixture identity to commit, releases, compares retained projections and
starts the next hand. It explicitly drops owned game/grants/configuration before
printing cleanup. Remaining local value projections drop at iteration end. No
HTTP process, socket, DB, temporary directory or background task is created.
Fixture commit proves ordering only; it does NOT establish real DB durability.

## Source Size And Review

Pure count excludes blank lines and lines starting with //, # or --, as requested.
Function size is measured in physical lines, a stricter bound than pure LOC.

| Changed Rust path | Physical | Pure | Largest function physical |
| --- | ---: | ---: | ---: |
| backend/src/ws/game.rs | 61 | 26 | trait declarations only |
| backend/src/ws/nlhe.rs | 273 | 240 | 35 |
| backend/tests/support/actor_fake.rs | 180 | 167 | 27 |
| backend/tests/room_release.rs | 221 | 189 | 50 |
| backend/tests/support/release_fixture.rs | 88 | 80 | 17 |
| backend/tests/support/release_custom.rs | 74 | 70 | 56 |
| backend/examples/room_release_consumer.rs | 126 | 118 | 84 |

Before adding release, nlhe.rs was 251 physical/219 pure. Final 240 pure is in the
warning band but below 250; split the room integration responsibility if a later
addition exceeds the cap. No actual size defect required a refactor this run.

Architectural self-review: each file owns its existing room contract/bridge or
one release proof/fixture concern. No new untrusted input, unsafe code, casts,
unwrap/expect, wildcard variant discrimination, defensive fallback, parameter
bloat, negative names, logging or resource-management layer was introduced.
Grant/fixture helpers serve repeated seat construction/scenarios. Release has
no redundant production post-removal query. Tests deliberately inspect observable
postconditions and preserve all pre-existing assertions.

## Diagnostics Limitation

Requested lsp_diagnostics on all seven changed Rust paths in parallel batches
after editing, and retried edited paths after subsequent fixes. Every request
timed out (daemon 30000ms or MCP -32001); none returned a clean diagnostic result.
The final example request also timed out. This known tooling limitation is NOT
reported as clean LSP. Compiler, full locked tests and all-target Clippy passed.

## Precise Changed Paths And Remaining Scope

- backend/src/ws/game.rs
- backend/src/ws/nlhe.rs
- backend/tests/support/actor_fake.rs
- backend/tests/room_release.rs
- backend/tests/support/release_fixture.rs
- backend/tests/support/release_custom.rs
- backend/examples/room_release_consumer.rs
- .omo/notepads/openholdem-platform/task20c0-engine-release.md

This is only the explicit minimal engine prerequisite pulled forward from 21.
It is not Task20 completion, Task21 completion or parent approval. Next unit owns
actor self-departure capability, chronology/presence ordering, connected/held
successor selection, WouldOrphanRoom, revision/circulation/publication atomicity,
SeatLease release ordering and native receipt. Wire leave, disconnect/expiry,
mid-hand fold/all-in departure, terminal retirement, close/failure retry, DB
coordination and UI/network activation remain outside this run.
