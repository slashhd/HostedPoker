# Exact Chip Previews

`money.ts` parses canonical decimal strings with Task 4's generated `ChipAmount`
schema and keeps arithmetic in branded bigint values through SQLite's signed
integer maximum. `formatMoney` produces the canonical wire/text representation.
The smaller buy-in (100000), circulation (1000000), denomination (8), and u32 count
limits are separate resource/business constraints, not a smaller money domain.
Number conversions are restricted to checked counts and bounded DP indices.

`ChipConfig` mirrors the Rust configuration/admission rules. Automatic admission
uses the selected buy-in to select denominations, reserves playable small chips,
then greedily distributes the remainder. Custom admission fixes the buy-in and
preserves the sorted denomination/count pairs, including a zero-count unit chip.
`Inventory.pay` accepts an **additional debit**, never a total street commitment.
Manual selections must be owned and cover that debit; only overpayment is changed.
Numeric mode accepts no manual selection and needs no inventory.

Use `ChipPreview.open()` for browser change/payment previews. It returns the one
shared service until its owner calls `dispose()`. Do not create per-slider workers
or run `ChangeTable.custom` on the main thread. The synchronous tables are exposed
for deterministic tests and off-main consumers; the browser service owns the
worker, FIFO cache, and lifecycle. Its strict request/reply parsers reject unknown
fields, numeric money, malformed counts, and invalid caps before custom allocation.

The service posts at most one job to the worker and holds at most one newer job
locally. A new request rejects previous promises with `Superseded`; `cancel()`
rejects current/queued previews without interrupting the bounded synchronous job.
That job retains its slot until its reply, preventing cancellation from spawning
replacement workers or an unbounded worker message queue. `dispose()` terminates
the worker, rejects outstanding promises, and permits a fresh shared service.
The cache keeps at most eight tables, evicting before allocation. One maximum-cap
table has 4000004 DP backing bytes; eight have 32000032 bytes, excluding bounded
keys, messages, and metadata. Tables are keyed by sorted values plus cap, not by
slider amount. Custom ties lexicographically prefer larger denominations.

Results are suggestions only. This module imports no application store, accepts no
balance mutation callback, and cannot apply a server action. Future integrations
must take balances only from parsed, revision-guarded server snapshots and cancel
previews when that authoritative context changes. Never credit a preview refund
or let a fulfilled preview promise replace an authoritative inventory.

Regenerate the Rust oracle with
`cargo run --locked --manifest-path backend/Cargo.toml --example export_chip_fixtures`.
Use the same command with `-- --check` for exact on-disk byte drift detection.
The parity test runs that check and compares TypeScript outputs against the actual
Rust API outputs; enumeration separately verifies arbitrary-coin optimality/ties.
`chip-preview.browser.ts` is a test-only browser driver, not an application entry.
`e2e/chip-preview.spec.ts` uses the existing Vite/Chromium harness and real workers.
