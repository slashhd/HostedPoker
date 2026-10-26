# Task20c2 Frontend Regression Gate

Date: 2026-10-25. Working directory for every command: `C:\Users\leovo\Desktop\Programmieren\HostedPoker` (MAIN only).

Scope: unchanged automated frontend regression gates on the current working tree for the backend-only intentional closure draft. This is not browser/UI QA, an independent review, or a final Task20 gate.

## Preparation

- Read `frontend/package.json` and `.omo/notepads/openholdem-platform/task20c1-parent-gate.md` before running gates. The prior 239-test/10-file result was context only; results below are from fresh executions.
- Root and frontend `AGENTS.md` reads returned file not found.
- Before running commands that generate files, `Test-Path -LiteralPath` returned `True` for MAIN `frontend`, `.omo/notepads/openholdem-platform`, and the already-existing `frontend/dist` directory.
- No source, configuration, package, or lockfile edits were made by this executor. No git operations, installs, direct Cargo commands, servers, browser sessions, commits, pushes, or new worktrees were run. Existing dirty WIP and metadata were not reset or cleaned.

## Actual Results

| Gate | Exact requested command | Fresh observed result | Exit |
| --- | --- | --- | --- |
| Tests | `rtk proxy npm --prefix frontend run test` | Vitest 5.0.3: 239 passed, 10 test files passed, no failed tests/files reported; duration 31.80s | 0 |
| Lint | `rtk proxy npm --prefix frontend run lint` | Biome checked 42 files in 204ms; no fixes applied | 0 |
| Typecheck | `rtk proxy npm --prefix frontend run typecheck` | `tsc --noEmit && tsc --noEmit -p ../e2e/tsconfig.json`; no diagnostics emitted | 0 |
| Build | `rtk proxy npm --prefix frontend run build` | `tsc --noEmit && vite build`; Vite 8.3.4 transformed 110 modules; built in 412ms | 0 |

Each invocation immediately captured `$LASTEXITCODE`, printed its `TASK20C2_<GATE>_EXIT=0` marker, and exited with that captured code. Test ran first; lint/typecheck/build then ran in parallel. Output was not manually truncated. All four commands completed within their 120000ms tool timeout; no long-command failure occurred.

Fresh test-file counts: protocol-views 26; lobby 31; protocol 53; lobby-isolation 7; foundation 6; chip-config 10; chip-preview-engine 17; change.property 2; chips 86; lobby-wire 1. Total: 239 tests across 10 files, matching the previous baseline without relying on its success claim.

## Generated Footprint And Warnings

- The unchanged test suite itself invoked Rust tooling: `export_chip_fixtures.exe --check` and the `lobby_wire` test executable, with backend compilation output. It reported `Blocking waiting for file lock on build directory`, then completed successfully. These were transitive npm-test actions, not separately issued Cargo commands. Backend build artifacts under `backend/target` may have been refreshed; no Cargo cleanup was attempted because backend ownership is elsewhere.
- Build generated/refreshed `frontend/dist/index.html` (0.35 kB, gzip 0.25 kB) and `frontend/dist/assets/index-h1tSWRZ9.js` (283.19 kB, gzip 87.20 kB). The pre-existing dist directory was left in place; no generated-artifact deletion or cache cleanup was performed.
- Vitest/Vite may refresh their normal local caches; no file-level cache delta audit was performed. This receipt is the only intentional file edit by this executor.
- Every command emitted RTK's no-hook-installed advisory. No hook was installed or metadata changed in response; the advisory did not prevent any gate from exiting 0.
- No server or persistent QA process was started by this executor. All four foreground commands returned. No browser/UI behavior or backend-only gate completion is claimed.

## Applicability

- `stale_state`: fresh executions used the current MAIN tree, not a prior green receipt. No source-freeze/hash or concurrent-change audit was performed.
- `dirty_worktree`: no git operations, reset, checkout, cleanup, or source/config/package edits; existing WIP was left untouched by this executor apart from normal tool-generated artifacts described above.
- `misleading_success_output`: exact captured exits and current counts are recorded above; automated regression success only, not UI QA or final gate approval.
- Long-command failure reporting: not triggered. Other applicability categories: N/A for this bounded automated regression task.
