# Task20c2 Interrupted QA: Recovered Raw Evidence

## Provenance And Limit

The final QA worker stopped on quota failures before writing its receipt. The original session `ses_e8d219683ffeHZzR7r4FpgXEBs` still contains actual completed tool parts in the local OpenCode SQLite store. Root recovered them read-only on explicit user Continue. This note records tool results, not a reconstruction from the worker's prose. No root product edits or QA execution occurred during recovery.

Retrieval: the coding-agent-sessions finder identified the exact original session; `opencode db path` returned `C:\Users\leovo\.local\share\opencode\opencode.db`. A read-only SQLite connection queried that session's `part` rows and decoded the completed bash tool states. Full query output was captured at `C:\Users\leovo\.local\share\opencode\tool-output\tool_174737490001lPowDi9kkakVq0`. The replacement task context could not resume the original worker (`Task not found for session`); no final QA or approval is inferred from that failure.

## Actual Completed Commands

| Command | Actual Result | Raw Part |
| --- | --- | --- |
| `rtk cargo test --locked --manifest-path backend/Cargo.toml --test room_close --lib` | exit0,84passed/2suites/7.47s | `prt_172df3d33001QU36HZgoMt1G47` |
| `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test room_close --lib` | exit0,80library+4realWS,zero filtered,6.88s+1.24s | `prt_172e030800011pCpsQGcv0OP37` |
| `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_close_consumer` | exit0,allfour literal scenario receipts below | `prt_172dfa60c0013Zh5CDUSBnlVoI` |
| `rtk cargo test --locked --manifest-path backend/Cargo.toml` | exit0,443passed/61suites/145.43s | `prt_172e0a1f5001JLCggjdjFPPzNF` |
| `rtk cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets -- -D warnings` | exit101,two new-test diagnostics below | `prt_172e3b4f8001A49mPg5AtpzVeF` |
| `rtk recall e40b59aee191 --full` | exit0 retrieving the FAILED Clippy output,not lint success | `prt_172e4616a001CvI1chj3FxcUmL` |

Commands captured and propagated `$LASTEXITCODE`. A successful recall command does not change Clippy's exit101. Formatting, all-target build and additional repeated wire runs were not executed after the lint failure. They remain pending, as does independent review. Results apply to the pre-lint-correction source, not any later refactor.

## Literal Consumer Receipt

```text
authenticated Close: subscribed=true; ACK then RoomClosed; fence released; same socket lobby/new room; old room unavailable; native close/logout; sockets/server/runtime/auth/database cleaned
authenticated Close: subscribed=false; ACK then RoomClosed; fence released; same socket lobby/new room; old room unavailable; native close/logout; sockets/server/runtime/auth/database cleaned
authenticated deferred Close: pending=false; acceptance without terminal; exact fixture receipt only; HandCompleted before RoomClosed at same committed revision; all owned resources cleaned; no DB durability claim
authenticated deferred Close: pending=true; acceptance without terminal; exact fixture receipt only; HandCompleted before RoomClosed at same committed revision; all owned resources cleaned; no DB durability claim
EXIT=0
```

These are actual standalone binary outputs and successful fixture-owned cleanup, not Task22 database durability or an OS-wide resource audit. The valid `buyIn:"2000"` request passed the preserved old-room 404/bounded-body assertion and reached same-socket lobby/new-room reuse.

## Exact Lint Blockers

1. `clippy::too_many_lines`: `backend/src/ws/delivery_rebind_tests.rs:27:7`, test function132/100 lines.
2. `clippy::significant_drop_tightening`: same file141:17, pending queue mutex guard can be explicitly dropped after its last assertion rather than at the containing block's end.

No allow attributes, suppression, assertions removed, or production fix is authorized by this note. A bounded test-only decomposition plus explicit guard drop must preserve same-principal authorization, no queue pop before NEW bind, exact three-frame FIFO, and success/error/panic cleanup.

## Source And Access State

Recovered final inventory tool part `prt_172e461700010k9oySCCOj6DnZ` reports19tracked+12new=31Rustpaths,empty staged stat,HEAD`6a7e3319aa624cc997752accbea8aae97ca30781`,noRUSTFLAGS/CARGO_TARGET_DIR overrides. Recorded rebind-test SHA256 was`E6011B5A35CB22D48A140D261F7A419B36A2D9782A5F3183DABA02830D2F6CFA`; `.cargo/config.toml` was`18CAA08F632696861C59E483FB4287A419FBB5169FDA12B9998B7D92DE1311CF`. Full31-path hashes are in that raw part. The worker issued31parallel diagnostic requests; no LSP-clean claim is made.

Four automatic QA model attempts failed usage access. The plan records Task20/C2 as blocked pending an explicit bounded user-authorized retry. Fresh diagnostic-only worker `bg_24fd5ede` / `ses_e8b8dd1eeffe7ae0aa3pcw2RNt` is the sole current Cargo owner; it may retrieve current errors but must not edit product source. No commit, push, configuration change or C2 approval has occurred.
