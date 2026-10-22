# Task19b Runtime And REST Checkpoint

- MAIN only. Production runtime landed ate0add23; authoritative discovery and secure REST admission landed atdec1134. Source and directly associated tests/consumers were committed separately from earlier solver/auth work. No unrelated local notes, browser state or data were staged.
- Tracking correction: base ws/lobby.rs had been omitted from dec1134 staging despite being present for working-tree tests. Parent added the unchanged tested105-line capture module in follow-up751cb85, without amending/replacing commits. Live-draft files remain separate uncommitted work until their gates pass.
- Parent read both runtime/REST implementations, ownership helpers, quota regression, strict input/CSRF/error mappings and real-service test/consumer paths. Found and required the preparation-order repair documented in task19b-runtime.md: creation limits now precede the single custom preparation through create_prepared, with no await between publication and actor installation.
- This checkpoint does NOT complete parent19: live subscriptions and final independent Task19 review are pending. Earlier solver/auth Oracle approval remains scoped to those earlier prerequisites.

## Parent Verification

| Scenario | Command from MAIN | Actual result |
| --- | --- | --- |
| Combined final runtime/REST tree | rtk cargo test --locked --manifest-path backend/Cargo.toml |357passed across54suites, including7doctests;89.40s, exit0. Includes quota regression,17 real-TCP lobby tests, actor/privacy/auth and existing WS/heartbeat cases. |
| Formatting | rtk cargo fmt --manifest-path backend/Cargo.toml --all -- --check | exit0 |
| All-target warnings | rtk cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets -- -D warnings | No issues, exit0 |
| Public runtime consumer | rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example runtime_consumer | process10120: one registry, two live seats, real NLHE hand; shutdown joined actor and invalidated its destination; exit0 |
| Independent TCP REST consumer | rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_http_consumer | process26840: create200, forged-CSRF join403, ID join200, seats2/value4000, repeated grantfalse; owned server/runtime/auth/DB shutdown completed; exit0 |

- All commands used the normal shared lean backend/target. Package/build lock waits completed normally; no separate target or flags were introduced.
- Compiler/Clippy are the explicit fallback for unavailable Rust LSP. Worker diagnostics timed out once per changed file; parent also observed the daemon timeout. No clean-LSP claim.
- Full-suite heartbeat failure observed during concurrent worker development did not recur in the parent final combined357 run. Keep the earlier failure recorded; do not label a retry as proof that an intermittent failure cannot recur.
- Actor settlement remains pending/trusted-test-only: runtime retains immutable requests but never acknowledges or publishes invented durable success. Task22 remains open.
