# C3 Run3 Parent Real-Surface QA

Status: PASS for the rows below; independent review pending, not C3 approval.

Parent read current core tracker/port/actor/admin, all native/wire proof sources, extracted shared resource owners and changed importer diffs. Frozen source is the full-QA candidate at HEAD4aa714742df8714cc7a12d1e63cb24d79a434543. No product edits by parent.

## Actual Parent Commands

Executed serially from MAIN through RTK after full-QA owner released Cargo at2026-10-28T00:23:16Z:

- `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_settlement_failure_native_consumer`: exit0,5 actual receipts, each explicitly fixture-only/no DB durability/cleanup complete.
- `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_settlement_failure_consumer`: exit0,3 actual AfterCommit/BeforeFailure/AfterFailure receipts, native control plus authenticated WS observations/exact fixture receipt only/owned resources cleaned/no DB durability.
- `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_close_consumer`: exit0,5 actual scenarios, immediate subscribed/nonsubscribed ACK-before-terminal and reusable fence, deferred active/pending exact-fixture completion-before-terminal, two-principal legal progress from delivered N+1 context. Actual teardown receipt and no DB durability labels observed.

Earlier parent current-byte commands also passed native5+library93 (including corrected single-admin expiry), wire3+C2close5, scoped all-example Clippy, and whole-backend alltarget/allfeature Clippy. Rust LSP attempts timed out, UNVERIFIED; no installs or clean-LSP claim.

## QA Matrix

| Row | Scenario | Command suffix | Expected | Observed | Verdict |
| --- | --- | --- | --- | --- | --- |
| 1 | Repeated explicit failure retries identical frozen outcome; exact success once | --example room_settlement_failure_native_consumer | native runner assertions and cleanup-gated first receipt | explicit fail/identical retries/exact success once receipt | PASS |
| 2 | Pause before/during failure survives storage Resume; separate postcommit unpause | same native consumer | both pause cases execute | two pause cleanup-complete receipts | PASS |
| 3 | Prior result and unauthorized/pending controls remain unchanged | same native consumer | old result retained; denied nonadmin/foreign/pending controls before authorized retry | prior-result and forbidden-control receipts | PASS |
| 4 | Authenticated Failed/Pending paired projection and prior result; native-only retry | --example room_settlement_failure_consumer | AfterCommit case executes real TCP/WS/HTTP assertions | exact-fixture AfterCommit cleanup receipt | PASS |
| 5 | Close before/after failure retains retry eligibility and completion-before-terminal/fences | same wire consumer | both close timings execute and clean resources | BeforeFailure/AfterFailure receipts | PASS |
| 6 | Adjacent C2 terminal delivery, same-socket reuse and legal other-principal progress | --example room_close_consumer | all5 old scenarios execute unchanged | all5 receipts plus teardown | PASS |

Artifact for every row: this note plus full underlying raw consumer transcripts and exact source identities in `task20c3-run3-final-qa.md` (manual consumer sections and final hash manifest). Parent tool transcript contains the three fresh command outputs independently; no copied output is substituted for execution.

No worker remains Cargo owner after this serial parent run; all commands returned. Consumers own and complete their existing cleanup before receipts. Historical tempPID39024 cleanup remains independently UNVERIFIED. This proves trusted fixture capability behavior, not Task22 durable persistence, actual application startup/full platform or wire Resume activation.
