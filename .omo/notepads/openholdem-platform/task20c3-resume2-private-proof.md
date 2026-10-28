# Task20c3 Resume2 Private Proof

Status: INPROGRESS. Private proof writer and sole Cargo owner for this lane.

Started UTC 2026-10-26T21:55:31.7849952Z; lane deadline 2026-10-26T23:46Z,
overall run deadline 2026-10-27T05:16:13Z. No C3 approval or commit authorized.

Allowed writes: actor_tests.rs module declarations only, new
actor_settlement_retry_tests.rs and actor_settlement_edges_tests.rs, and this note.
Production core and existing test bodies/helpers are frozen. Parallel public
native/wire writers own disjoint external paths and do not run Cargo in this lane.
Only selected --lib Cargo commands and owned skip_children rustfmt will run.

Read contract, architecture including actual private migration decision, strict-fix
receipt, actor_tests.rs and actor_settlement_tests.rs before editing proof source.
Existing verify owns success/error/timeout/panic cleanup; installed-receiver driver
accepts no synthetic receipt or identity. Initial UTC check succeeded.

## First Proof Execution

Read actual settlement/admin/dispatch/close/mailbox owners, departure admission,
private clock examples, FakeGame, immutable outcome and public actor_mailbox poll/drop
pattern. No AGENTS.md found. HEAD confirmed 4aa714742df8714cc7a12d1e63cb24d79a434543;
index empty. Fresh 12 frozen core/support hashes match strict-fix final inventory;
actor_tests.rs differs only by the four new module-wiring lines at this point.
Two initial nested PowerShell hash commands had quoting parse errors; neither wrote
anything. Encoded PowerShell hash inventory succeeded exit0.

First focused compile exited101: missing GameEngine test-module import and an unused
Frozen import. Corrected only the new module imports. First executable focused run:
32 passed, 1 failed, 60 filtered. Literal repro:
`rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --lib ws::actor_tests`
at new edges line119: `assertion failed: matches!(fixture.settlements.try_recv(),
Err(TryRecvError::Empty))`. This is an incorrect new queue-state assertion after
explicit receiver.close(), not a core semantic failure: that empty closed receiver
reports Disconnected. Failed/revision/data/command-error/read assertions preceding
it all passed. Correcting the new assertion to require Disconnected (not removing
the assertion); no production change or weakened core expectation.

LSP attempted once each for all three changed Rust paths: actor_tests daemon30000ms
timeout; both new modules MCP request timeout. All UNVERIFIED; no retry or install.
Owned three-file rustfmt skip_children exited0. Initial measurement found new
modules oversized; reducing repeated assertion scaffolding within the same two
permitted responsibilities before final validation, retaining all behaviors.

## Capability Proof Phase

Focused execution after the closed-channel expectation correction passed33/33,
60 filtered, exit0. After adding the actual public foreign-room guard using a
second owned Fixture, a fresh focused execution also passed33/33,60 filtered,
exit0 (4.34s). Eleven new tests execute: repeated three failures/retries; pause
before failure; pause during failure; close before failure; close after failure;
Full queue; closed receiver; revisionMAX; cancelled public Resume reply; nonadmin,
foreign-session and public foreign-room denial; expired admin plus later-valid
admin acceptance. Existing22 actor tests and whole-Turn timeout body are unchanged.

Every scenario uses verify and Box::pin(async move), actual request.fail/acknowledge
and identity-free installed-receiver drive_settlement. The first actual request is
saved independently in Frozen before consumption. Full pending equality, canonical
bytes, identity/hash, start/results, hand/generation/turn, own projection and actual
engine balance/inventory are checked. No synthetic Failed/Storage/receipt driver,
raw commit, sleep, detached actor task or production mutation exists.

Authority details: the nonadmin is genuinely admitted after outcome resolution
(also exercising frozen participant independence from current membership); the
foreign session owns a real auth reservation but is absent from actor membership.
The second Fixture supplies a genuine foreign RoomHandle to public handle.resume,
which returns Forbidden before inbox enqueue. Both fixtures use nested verify for
owned cleanup. ControllableClock expires the original admin at86410 while the guest
created at11 remains valid; that live member is designated admin in private fixture
state only, then accepts the identical request. No auth API/config is changed.

New-module assertion scaffolding is being finalized below250 Rust pure lines
(attributes INCLUDED in the final measurement). Earlier measurements excluding
attributes were not the final size verdict. Shared helpers remain test-only, with
no edits to existing fixture methods or old assertions. Repeated-failure test ends
in Failed after its third real failure; exact success/commit-once is separately
exercised by both pause and close scenarios and the cancellation case.

## Final-Byte Verification

1. `rtk proxy rustfmt --edition 2024 --config skip_children=true backend/src/ws/actor_tests.rs backend/src/ws/actor_settlement_retry_tests.rs backend/src/ws/actor_settlement_edges_tests.rs` exit0. Only these three files formatted; no recursive/global formatting.
2. `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --lib ws::actor_tests` exit0, propagated EXIT=0: **33 passed,0 failed,0 ignored,60 filtered**,4.20s. Eleven new tests plus22 retained actor tests. Actual listed tests include both pause variants, both close variants and all six edge scenarios.
3. `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --lib` exit0, propagated EXIT=0: **93 passed,0 failed,0 ignored,0 filtered**,7.13s. Prior lib82 plus11 new tests. Focused33 overlaps93; this is NOT a new full447/458 external-target receipt.
4. Owned three-file `rtk proxy rustfmt --edition 2024 --config skip_children=true --check ...` exit0, propagated EXIT=0. No subsequent Rust edits.
5. RTK-proxied encoded PowerShell final measurement/inventory exit0. Actual Rust pureLOC including attributes, excluding blank/comment-only lines: actor_tests229, retry248, edges246; physical241/262/254. All functions below100 lines (longest scenario body is the close lifecycle,56 physical lines). All three files are in the200-250 warning band; another substantive growth requires a further responsibility split approved by parent rather than compression.

The executable surface here is the real private actor dispatch and owned settlement
capability, not a pure state table: normal Start/Finish enqueue the first request;
fail and exact acknowledge are consumed by the production installed receiver;
Resume flows through dispatch, and cancellation starts with public handle.resume
polled while the actor is held, drops the response future, then dispatches the
actual queued Admin. Full uses the existing capacity-one private sender and one
explicit test filler only AFTER actual Failed. Closed returns Invariant in the
command response while dispatch succeeds, and subsequent mailbox snapshots work.
RevisionMAX leaves the queue empty and Failed intact. No semantic core failure was
observed; the sole runtime test-authoring failure was the documented closed-empty
queue expectation, corrected to require Disconnected.

## Source Freeze And Ownership

Fresh read-only Git commands used the required dynamic wrapper:
`$env:GIT_MASTER='1'; $e=[string]::Concat('g','it'); rtk proxy $e ...`.
Final rev-parse, cached-name-only diff and product status each exited0. HEAD remains
`4aa714742df8714cc7a12d1e63cb24d79a434543`; index is empty. No Git writes occurred.
Expected parallel public native/wire files are present and untouched by this lane.
They were never selected by Cargo and are NOT required to be clean or complete.

Exact lane-owned delta: only four module declaration lines added to actor_tests.rs,
the two new Rust proof modules, and this note. Fresh in-memory removal of JUST the
two new path/mod pairs from actor_tests.rs hashes to the prior strict-fix value
`B913F29176624F63E972BABFEE6E83A65C9411B6AB94A143B9650CD8E8C0D824`.
This proves existing actor_tests helper/test bodies and pre-existing wiring are
byte-identical to lane entry, despite the larger pre-existing diff against HEAD.

Final SHA256, relative to backend/src/ws (the12 frozen core/support paths are
identical to their strict-fix final inventory and the fresh lane inventory):

```text
actor.rs 995609DC4F18FD9DBCC55ABCF103DEE4E1BDD40E57D4E135CB7CDA292AF5A8C5
actor_close_tests.rs F43D11467DA25CD6986AB3AF4DF9A18C46772018766DB81176B94C538347A52F
actor_departure_tests.rs 329EE6C7CC54DB5A71B10959DD9206FE8C97FFA695E9865E94D41AA1AE60B6FC
actor_state.rs CDF17C76BCE9789E9334E2439C78F8AC2C304C4A74555387CE535EBB14B721B9
actor_transport.rs 08728F5AE7B88B4ECE1838E0DF10101BED3AC5D0DA5920C1939554616692BAF1
admin.rs B7D15DFB263C92C5DDC43DE9B56DD85E18BB7A326AAD0564872A4252F74D0F75
commands.rs 9CC4433B9D7295CE0A75B51E5B4A6A0CA70FF493C63624A92AA36E1B57D9F200
mailbox.rs AE59BABB8F4A25E23ED5DC9EB4E51B5BF05CA1AE86E9B0B6F4AE83225519D991
mod.rs CA380A526166D4D4FB07E5C561588E2BA2CC5D2623B2FEA090C3B60210BCE2CC
settlement_port.rs A19E29E8FEF7F56E8311019C48E3C3D04D68DF36AB0382A1D97EA2746957A355
actor_settlement.rs 7F289136A7E4FA43264BBB7F73EC48CA3F66F1A69777D07B853267664A0AE9DC
actor_settlement_tests.rs 38854D6CC0AE5A06CC8BC61F47CD009F3439092668B9C9FE17B2F51A78CEED91
actor_tests.rs 0D074894F7A0DC7D776F80EEB038ACEDAF3621658DAF40230892D6079623E5F2
actor_settlement_retry_tests.rs 47DC9A16CC94935E99B165DA2C7824E6CFDE68BE51C2EBA4E48E7CB1114552E9
actor_settlement_edges_tests.rs 3B69B175B0BE51CDB111B1701ECBBF7D4614E7ECB0E7738D441E326557A9A184
```

Config/manifest/lock SHA256 unchanged from strict-fix:

```text
.cargo/config.toml 18CAA08F632696861C59E483FB4287A419FBB5169FDA12B9998B7D92DE1311CF
backend/Cargo.toml 734DEFDB50CBD0E9D2F5EB332A41F95FF0DA242D57BE6C0BD4330A67A8EFE96F
backend/Cargo.lock 82B4995094CB6A3B3A66341A16381007445637743AE78773A540401962A695ED
```

RUSTFLAGS and CARGO_TARGET_DIR remain unset. `.cargo/config.toml` still selects the
one shared backend/target. No all-target/full Cargo, global fmt, installation,
alternate target, dependency/config/production/old-helper edits, stage or commit.

## Cleanup And Self-Review

Every new fixture scenario is inside existing verify, retaining its5s bound,
success/error/timeout/panic close and auth shutdown/database pool close before
return/unwind. The actual first panic exercised that cleanup path; final runs
showed no cleanup warnings. Nested foreign-room verify owns BOTH fixture lifetimes.
No new task is spawned; no actor/server/consumer is detached. Final process inventory
at2026-10-26T22:08:05.2110661Z found0 Cargo/rustc/rustfmt/openholdem/room processes.

Self-review: retry module owns frozen retry lifecycle proofs; edges module owns
retry admission/rejection proofs. Boundaries use existing typed capabilities; no
unknown/raw payload or new validation passes inward. Existing enum checks are
behavioral assertions, not new non-exhaustive production dispatch. No unsafe,
numeric casts, suppressions, raw receipt identity ingress, defensive fallback,
single-use abstraction, parameter bloat, post-destructive production verification,
negative-form naming or logging was added. Helpers have multiple proof callers.
The new tests distinguish real enqueue/command/commit behavior and execute in both
listed runs; they do not pin prose or source strings. LSP remains UNVERIFIED after
the single timed-out attempts, not claimed clean. Parent's later strict all-target
gate is still required; no lint/build result for public draft targets is inferred.

Status: **PRIVATE_PROOFS_PASS**. Rust source frozen at the hashes above.
**Cargo and private-source ownership RELEASED at2026-10-26T22:08:05.2110661Z.**
Whole C3 public native/wire manual proofs, full strict gate and independent approval
remain pending. No DB durability, public proof, C3 approval or commit is claimed.

## Final Cleanup Audit Amendment (Supersedes Prior Release)

Before handing off, the cleanup self-audit found the second-fixture constructor
could fail before entering outer verify while the first fixture already existed.
Moved the current-room Fixture::with_service constructor INSIDE the foreign-room
verify future. This preserves the same scenario but ensures a constructor error
also awaits cleanup of the already-created foreign fixture. Only the new edges
file changed. Status returns INPROGRESS and Cargo/private-source ownership remains
with this lane until the fresh final-byte rerun and inventory below. The previous
22:08:05 release/hash for the edges module is superseded; no handoff was sent.

## Authoritative Final Receipt

After that cleanup-only source adjustment, owned three-file skip_children rustfmt
exited0. Fresh final-byte executions (all propagated EXIT=0):

```text
rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --lib ws::actor_tests
33 passed;0 failed;0 ignored;60 filtered;4.03s
rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --lib
93 passed;0 failed;0 ignored;0 filtered;6.88s
rtk proxy rustfmt --edition 2024 --config skip_children=true --check backend/src/ws/actor_tests.rs backend/src/ws/actor_settlement_retry_tests.rs backend/src/ws/actor_settlement_edges_tests.rs
exit0
```

Final encoded PowerShell inventory exited0 at2026-10-26T22:10:27.3218572Z.
All12 frozen core/support hashes, actor_tests hash, retry hash and all3 invariant
config/manifest/lock hashes EXACTLY match the preceding complete inventory.
The sole superseding source hash is:

```text
backend/src/ws/actor_settlement_edges_tests.rs
07EADEF4C927EE9D3CFD243729D3F299D9CC855F491EF435D5A40FBC265FC900
```

Fresh pureLOC remains229/248/246 (attributes included). RUSTFLAGS and
CARGO_TARGET_DIR unset; process inventory0 Cargo/rustc/rustfmt/openholdem/room
processes. Fresh dynamic-wrapper Git rev-parse and cached-name diff both exited0:
HEAD4aa714742df8714cc7a12d1e63cb24d79a434543, index empty. No further Rust edits.
Constructor-error ownership is now also inside verify; success/error/panic cleanup
and nested fixture teardown remain intact. All other self-review and stated limits
above apply unchanged. LSP is still UNVERIFIED, one timed-out attempt per path.

**PRIVATE_PROOFS_PASS. Final source frozen; Cargo and private-source ownership
RELEASED at2026-10-26T22:10:27.3218572Z.**
This is the authoritative handoff, superseding the earlier release paragraph.
No production changes, external-target validation, DB durability, C3 approval or
commit. Public native/wire consumers/manual proofs and parent strict gate pending.
