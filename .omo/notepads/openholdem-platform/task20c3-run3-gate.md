# Task20 C3 Run3 Independent Gate

VERDICT: INPROGRESS
Started UTC: 2026-10-28T00:26:12.4585773Z
Review bound: 60 minutes from start (2026-10-28T01:26:12Z), also before absolute deadline 2026-10-28T02:08:52Z.
Scope: independent leaf review in the authorized main checkout; no product, index, HEAD, configuration, lockfile, or worktree changes authorized. Cargo ownership accepted for targeted verification; shared backend/target only.
Last actual phase: initialized durable review record; source and evidence inspection pending.
Historical missing or expired reviews are not approvals. Incomplete review remains INCONCLUSIVE, never APPROVE.

## Phase 1: Authority And Source Identity

- Read normative C3 plan, architecture (including actual Q1-Q6 and private-migration decisions), contract, current Task20 plan entries, shared learnings/issues, run3 recovery history, fixture recovery, expiry repair, final whole-QA receipt and parent manual QA, and all nine commit groups. Run1/run2 expiry and inaccessible deep-high fixture worker remain historical incomplete work; replacement fixture repair is backed by actual commands, not session inference.
- Current read-only Git status is 19 modified backend Rust paths plus 23 new Rust paths; tracked mixed platform-plan changes and other untracked evidence are outside product scope. Recent history ends at expected 4aa7147. No repository AGENTS.md found.
- At actual UTC 2026-10-28T00:27:16.1629658Z, independently hashed ALL 394 manifest rows (390 product plus four Git controls) from final QA: zero mismatches. This includes all 42 candidate files, index, HEAD/ref, Git/Cargo configuration and lockfiles.
- First hash probe failed before execution because nested PowerShell quoting stripped string delimiters. Corrected using EncodedCommand; no source/index operation occurred. Both attempts are retained in this review's tool transcript. The successful command is RTK-proxied read-only PowerShell, regex parsing `path SHA256` rows and comparing Get-FileHash SHA256 for every path, requiring exactly 394 rows and zero mismatches.
- Read raw full-QA suite result lines, doctest names, frontend outputs, consumer receipts and final preservation section rather than relying on the opening INPROGRESS heading. Final disposition at lines1666-1668 is COMPLETE with Cargo released00:23:16Z; 458 non-doc tests/61 nonempty suites plus eight docs, 239 frontend/10 files, strict/fmt/build and three consumers are evidenced. Parent separately ran all three consumers. These are predecessor evidence, not my own executions.
- LSP stays UNVERIFIED (known timeouts; no retry/install). Historical temp39024 cleanup remains UNVERIFIED. Current phase: source audit in progress; no verdict yet.

## Phase 2: Source Audit Completed

Read EVERY complete current file in G1-G9 (42 unique paths, including all 23 untracked), not just tracked diffs. Independently read the complete tracked production/fixture diff plus neighboring engine outcome/completion, actor close/member publication, runtime ownership, codec, delivery, auth leases, old native settlement/admin tests, and Poker/Table owners. No product writes.

Representative flows traced:
1. Normal finishing action -> finish_transition -> submit_settlement -> owned fail -> current borrowed receiver -> Failed revision/publication -> authorized native retry clones engine pending -> exact success commit. References: actor_state.rs:187, actor_settlement.rs:57/90/111, settlement_port.rs:40/50. No reconstruction or second cached outcome.
2. Pause before/during failure -> storage Resume preserves Control -> exact success calls committed_control -> Paused -> separate postcommit Resume. References: admin.rs:66/115, actor_settlement.rs:133, native/scenarios.rs:65; private retry tests:139.
3. Close before/after failure -> only authorized Failed retry bypasses guard -> repeated InFlight Resume Closed -> exact success publishes HandCompleted -> same-loop finalize_close clears memberships before terminal at same revision. References: admin.rs:71-78, actor.rs:189-194, actor_close.rs:41-79, wire/transitions.rs:155.

Edges traced: wrong success/drop and initial closed port become Unconfirmed without revision or retry; Full/Closed retry returns Busy/Invariant before tracker/revision/control/close mutation; MAX retry revision is checked before enqueue and remains a rejected Admin command (dispatch:58-64); accepted reply cancellation does not undo dispatch; expired/foreign/nonmember/nonadmin authority rejects before Failed bypass; consumed old capabilities have no second terminal ingress; exact completion repeats have no live receiver and cannot recommit. Borrowed `receiver.await` in tracker wait:45-52 remains installed when inbox wins select; no take/drop-before-selection defect.

Private proof migration uses actual attach-returned requests and identity-free drive_settlement; compile_fail covers fail followed by acknowledge use-after-move. The Full queue filler is only queue pressure, not a synthetic receipt injection. Expiry fixture retains sole original admin through rejection, then exclusively hands over and publishes at edges_tests.rs:246-249. No Storage command remains.

Shared owner extraction verified against removed bodies: one Fixture/HTTP/socket implementation, rich facades preserve old callers and cleanup, immediate-close narrative moved with unchanged behavior. C2 deferred/progress changes are imports only. New C3 roots select minimal owners rather than suppressing unused warnings. Paired overlay is phase at admin.rs:29 and Failed current hand at actor_transport.rs:80; recipient engine data remains unchanged. Wire Resume/Pause/Settings remain rejected by codec.rs:89-94.

No blocking source finding identified at this phase. Independent execution follows; this checkpoint is not approval.
