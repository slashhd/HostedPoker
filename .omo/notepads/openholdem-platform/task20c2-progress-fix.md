# Task20c2 Progress Fix: Stopped On Exact Wire Deadline Contract

## Outcome

ESCALATE: deep-high. No fix is retained. The unpublished revision was reproduced with a genuine bounded two-principal WS RED before production edits. Oracle's four-line post-dispatch correction delivered the missing update, but the exact same-turn/deadline assertion then exposed an existing wire deadline projection discrepancy. The explicit instruction to STOP on a genuine unexpected semantic issue applies. No assertion was weakened, no out-of-scope projector was edited, and only this note remains changed by this increment.

MAIN was `C:\Users\leovo\Desktop\Programmieren\HostedPoker`, HEAD `6a7e3319aa624cc997752accbea8aae97ca30781`. No other worker was launched. Git was read-only through `$env:GIT_MASTER='1'; $e=[string]::Concat('g','it'); rtk proxy $e ...`. No index writes, commits, installs, target/configuration changes or RUSTFLAGS were used.

Read the actual `task20c2-review.md`, fresh terminal decision in `task20c-architecture.md`, intentional-close contract, recovered QA and frozen rebind lint receipt. Read actor run/close/transport/state, existing room-close/deferred/wire helpers, Table fixture, socket helper, Http ownership and DTO views before editing. The frozen rebind regression was not edited.

## Actual Commands And Exits

Commands ran at MAIN and captured `$code=$LASTEXITCODE`, printed the listed marker and returned that code. RTK proxy returned full output, so no compressed-error recall was needed. Parent directories were checked with `Test-Path -LiteralPath` before artifact-generating commands.

| Command | Marker / exit | Actual observation |
| --- | --- | --- |
| `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test room_close` | `BASELINE_WIRE_EXIT=0` | All existing 4 cases passed, 0 filtered, 1.65s. |
| `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test room_close deferred_close_publishes_context_for_other_principals_legal_wire_action -- --exact --nocapture` | `PROGRESS_RED_EXIT=101` | First fixture attempt: exactly 1 executed / 4 filtered; setup guard reported B was not current actor; owned teardown completed. This is NOT the publication RED. |
| Same exact command, after legal opening A call | `PROGRESS_RED_EXIT=101` | Exactly 1 / 4 filtered; 5.55s bounded receive timeout waiting for A ordinary update after its acceptance; teardown completed. No production edits yet. |
| Same exact command, B wait placed before A update wait | `PROGRESS_RED_EXIT=101` | Definitive publication RED: exactly 1 / 4 filtered, 5.53s. Printed `A close ACK accepted at N+1; B waiting for unsolicited ordinary intent context`, then teardown receipt, then `Error: "deadline has elapsed"`. Production actor hash still baseline. |
| Same exact command, after post-dispatch production correction | `PROGRESS_GREEN_EXIT=101` | NOT GREEN: exactly 1 / 4 filtered, 0.55s. Missing-update timeout disappeared; B received the update, but exact preservation assertion failed. Teardown completed. |
| Same exact command, with diagnostic error separating turn equality from other assertions | `PROGRESS_DIAGNOSTIC_EXIT=101` | Exactly 1 / 4 filtered, 0.53s. All revision/hand/phase/recipient assertions passed; exact turn comparison reported the 1ms discrepancy below. Teardown completed. STOP. |
| `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test room_close --lib` after restoring all my product edits | `RESTORED_FOCUSED_EXIT=0` | 80 library + 4 wire passed, zero filtered, 7.68s + 1.17s. This is restored-baseline verification, NOT fixed-progress GREEN. |

The consumer, all-target strict Clippy, fmt check and locked all-target build were not run on a candidate: the explicit semantic STOP was reached before those gates. No 85-test result or five-scenario receipt is claimed. Existing recovered 84/four-consumer receipts remain historical evidence only.

## Definitive RED Setup And Candidate

The new helper reused `Http::new`, `Table::new(..., 2, 2)` and authenticated socket helpers. Table admin A is member/token 0; B is member/token 1, and the helper required different player IDs. It started a hand, explicitly subscribed A, received A's actual opening snapshot, checked Call legal, and sent that legal wire Call using the opening snapshot IDs/revision/turn and `paymentSelection:null`. It consumed A's ordinary update and acceptance. B then explicitly subscribed once, received its actual active RoomSnapshot N and ACK, and was asserted to be the current actor (not A).

A sent wire Close on its separate authenticated socket. Its next received frame had to be Accepted at exactly N+1. B then awaited the unsolicited ordinary StateChanged update; neither principal requested a snapshot or resubscribed after Close. This is where the definitive pre-fix bounded timeout occurred. The helper's intended later path checked exact same hand/turn/deadline/phase/legal actions, sent a legal B Fold exclusively from that delivered payload, checked accepted action and settling, acknowledged only the exact fixture settlement identity, then required each subscribed socket's HandCompleted before RoomClosed at one committed revision and memberships gone at terminal. That later path did not execute because the strict turn assertion failed after the publication candidate.

Only production candidate, in `actor.rs::run`:

```rust
let had_close_intent = self.close_intent.is_some();
self.dispatch(message)?;
if self.finalize_close()? {
    return Ok(());
}
if !had_close_intent && self.close_intent.is_some() {
    self.publish_transport(crate::protocol::events::ChangeKind::StateChanged);
}
```

No revision guard, hand, turn, deadline or state-machine change. Immediate finalization still came before ordinary publication. The existing deferred helper candidate replaced only its explicit resubscription with receipt/assertion of the unsolicited StateChanged at accepted revision and actual phase; snapshot/duplicate/pause/resume/fence/settlement/order assertions remained. The consumer candidate appended the new scenario after the four existing scenarios. All these candidates were restored, not shipped.

## Unexpected Runtime Evidence And Decision Needed

Actual diagnostic error:

```text
B turn/deadline changed:
before=Some(TurnView {
  turn_id: TurnId(TurnId(530d605b-53e1-856e-d267-8f0186b9554d)),
  player_id: PlayerId(PlayerId(4e999c43-e9c0-49fe-b11c-a43ca540a1ae)),
  deadline: UnixMillis(Counter(1792956423897))
});
delivered=Some(TurnView {
  turn_id: TurnId(TurnId(530d605b-53e1-856e-d267-8f0186b9554d)),
  player_id: PlayerId(PlayerId(4e999c43-e9c0-49fe-b11c-a43ca540a1ae)),
  deadline: UnixMillis(Counter(1792956423898))
})
```

Read-only follow-up found `backend/src/ws/nlhe_transport.rs:82-98`: every projection separately obtains wall-clock `now()` and adds `turn.deadline.saturating_duration_since(tokio::time::Instant::now()).as_millis()`. Independent millisecond truncation/sampling can yield different serialized absolute deadline values for the same authoritative turn. The new publication invokes that existing projector again. This explains the observed 1ms difference without a changed actor Turn; it is not a missing-update timeout anymore.

Decision cannot be made within the brief: authorize a narrowly scoped stable wire-deadline projection fix (outside production allowlist), or explicitly define a precision-aware wire proof while retaining an exact authoritative-turn invariant. The latter would change the requested exact wire assertion and must not be silently chosen. No tolerance, fallback, retry or resnapshot was added. Actual database coordination remains Task22; later identical-outcome failure/resume is unchanged.

## Cleanup And Diagnostics

Every scenario attempt recorded its Result before cleanup, closed and dropped every owned socket, aborted the actor on error and awaited cancellation (bounded 5s join with abort-on-timeout), then awaited Http shutdown (server, room runtime, auth, DB). The real output `two-principal progress teardown: sockets/server/actor/runtime/auth/database cleaned` preceded propagation of each error. No durability or OS-wide leak audit is claimed.

At the stop, five parallel LSP requests were attempted once for actor.rs, room_close.rs, close_deferred.rs, close_progress.rs and room_close_consumer.rs. Actor request reported daemon timeout after 30000ms; the other four reported MCP request timeout. All are UNVERIFIED, not clean. No installation/configuration workaround.

Restoration used only inverse apply_patch edits of this increment, not Git reset/checkout. The temporary new helper was removed and the other four files restored byte-for-byte. No test was deleted to claim a passing fix: the entire unshippable candidate was withdrawn under the explicit stop instruction. No debug process or artifact remains besides this evidence note and normal shared Cargo build output.

## Fingerprints

Initial inventory: 31 dirty Rust paths (19 tracked, 12 new), matching the frozen rebind receipt. Candidate inventory: 32 (one new close_progress.rs); 27 original non-owned paths were byte-identical throughout, including rebind. Four original allowed paths were candidate edits. Final restored inventory: exactly the same original 31 paths, ALL 31 hashes identical to initial. Thus the existing 30 paths other than actor are preserved at handoff as requested, and actor is restored too. Initial/final complete path/hash set equals `task20c2-rebind-lint-fix.md:52-88` with its after-rebind hash `8D01B0546B10D6A7E0931137CC448CA5A5165421B36F067DBD63EC9849215B85`. This set was freshly printed at entry and after restoration, not assumed from the prior note.

| Path | Initial and restored SHA256 | Final candidate before restoration SHA256 |
| --- | --- | --- |
| backend/src/ws/actor.rs | 1E6B5E5A1E433C6E542712651E35A28D14CE1300CEA54B9ECE7C58C8B5A4DF26 | 08E3F9CE212127C0385578D53E02316A85C2F64A524D077EF8C1A8DCB74999F4 |
| backend/tests/room_close.rs | A3C2056EE202BD026E5011A9D3FE0241B1D84B62331ABBCD9BA30633ABAF83A4 | 3B40F89CDF20E72FA0F8C72DEADB30B9FBF9F40035A745F7B512B1E9C78ED324 |
| backend/tests/support/close_deferred.rs | 0B836BEDED80EF05B7285D477FD81FB74B79B640947B8D7237BE57C18CADED2A | 19996BD08CDB3FDD111B5CA3EF75B68E069D7AAFE075DA6030B9685BF4EB3803 |
| backend/examples/room_close_consumer.rs | 184240483832F142EB81E2D4E49D27D808F7C35774FBA89056CB9D4325A89224 | 87BE34D43F9F9D510CA15F5177397BBB84B87578241B2E0680F006E84E2AAF69 |
| backend/tests/support/close_progress.rs | absent | 91E3F67B2C8E22DDE89621B7C89897F8578FA605B8DA0846FD8A182F56C65235 |

Earlier observed helper candidate hashes: first corrected setup `5FE7FFFBCD07BE6D3C341EB925BD7146DEC7CD9D040829B7AF779D90B548AA5A`; definitive B-first RED `14494CC44F39EA63820746238EC4F5DA00BD169517C74ECADEB4C2C53A685D71`. Baseline actor hash was printed immediately before both bounded REDs. The first fixture-attempt helper and intermediate generic-failure candidate were not independently fingerprinted; no claim of complete per-edit candidate hashing is made.

`.cargo/config.toml` initial, candidate and restored SHA256 remained `18CAA08F632696861C59E483FB4287A419FBB5169FDA12B9998B7D92DE1311CF`. Shared backend/target unchanged in selection. `git diff --cached --raw` empty at candidate/final snapshots; HEAD unchanged. All product changes made by this increment were restored. C2 remains WITHHOLD; no final Oracle approval or full Task20 completion is claimed.
