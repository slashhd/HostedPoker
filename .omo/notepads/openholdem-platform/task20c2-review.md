# Task20c2 Independent Review

Current final verdict: **APPROVE / HIGH confidence, no remaining findings**, issued by the actual durable deep-high independent replacement gate. See `task20c2-gate-final.md` for the complete source audit, seven own focused cases, five-scenario consumer and final32hash preservation. This is not a successful Oracle continuation. Earlier WITHHOLD/access failures below are authentic historical phases. Approval is C2-only; local landing is separate and parent Task20 is not complete.

## Initial Core Audit: WITHHOLD

Actual returned Oracle review `bg_4bc1c8f5` / `ses_e8b87cf96ffeQjCE5nOlXco6UM`, read-only, high confidence. This is the ONE independent reviewer; resume the same session for final delta and gate. No unconditional approval, commit or parent Task20 completion.

### P1: Deferred Intent Advances An Unpublished Action Revision

`actor_close.rs:29-38` increments the authoritative room revision on acceptance without publishing replacement room context. `actor_transport.rs:138-143` gives the accepted revision only to the requester. Other subscribers retain the old snapshot revision and their otherwise-current action is rejected by the correct revision guard at `actor_state.rs:133-135`. Hand, turn and deadline need not have changed. Timeouts still progress, but that does not meet the deferred-close action-progress contract.

Existing direct close tests manually use the accepted revision; the deferred wire helper resubscribes and its native fold helper reads a fresh snapshot. Those tests mask the missing unsolicited publication. Reviewer asks for a deterministic two-principal wire regression: B receives the current active snapshot, A requests close separately, B must receive the new revision and submit a legal action from that actually delivered context without hidden native refresh/resubscription. Reprove exact completion before terminal afterward.

Chosen correction: after dispatch has queued the acceptance ACK, publish one ordinary `RoomUpdated(StateChanged)` only when a NEW close intent is deferred. Preserve hand/turn/deadline and actual playing/settling phase. Immediate close must still emit ACK then terminal without this extra update. Do not publish inside `request_close`, which would put the update before the requester's ACK. Use the post-dispatch seam around `actor.rs:196-199`. Any implementation must first capture the new regression's RED and retain the action revision guard unchanged.

### Other Core Invariants

Reviewer found no other production blocker in this initial pass: exact receipt commits and publishes HandCompleted before finalization; bounded inbox drain, authority-free tombstone, member fence release before terminal visibility; completed-intentional versus fatal/cancelled Drop distinction; bounded FIFO and per-recipient failure isolation; no implicit subscription; old critical frames preserved across new binding. Current ordinary Resume rejection is valid for C2, with identical failed-outcome retry reserved for the later typed seam. No database durability claim.

### Still Required For Final Gate

Initial review intentionally excluded unconditional approval while the new rebind test was undergoing its two test-only lint corrections. Supply its final one-file delta, actual final source/path hashes, fresh strict Clippy/fmt/build, focused and full backend/wire repeats, real consumer/cleanup, frontend applicability and honest diagnostic limits. Also supply the demonstrated progress correction and its RED/GREEN proof. Rust LSP timeout remains UNVERIFIED, not clean. Reviewer ran no Cargo while the separate worker owned it.

## Lint Delta Available After Initial Review

Worker `ses_e8b8dd1eeffe7ae0aa3pcw2RNt` reports exact1/adjacent11 tests, strict all-target Clippy, fmt and all-target build pass after changing only `delivery_rebind_tests.rs`; other30producthashes unchanged. Parent reads the final source and receipt before forwarding it. This is worker QA, not a replacement for this independent gate. See `task20c2-rebind-lint-fix.md`.

## Publication Reproduction And Clock-Proof Escalation

Correction worker `bg_0fea8f76` / `ses_e8b7e58e1ffeYrfsPHf05czVwr` actually reproduced the review finding before production edits: exactly one two-principal wire test executed, A received its accepted N+1 ACK, B timed out waiting for the unsolicited update in5.53s, owned cleanup completed before exit101. It first corrected an invalid B-current-actor setup; that earlier setup failure is NOT the publication RED.

The four-line post-dispatch candidate removed the missing-update timeout, but a new exact TurnView equality assertion exposed existing projector precision: identical turn/player with absolute wire deadlines differing1ms. `nlhe_transport.rs:82-98` independently samples wall time and floored monotonic remaining time per projection; the candidate never changed actor Turn/deadline. The worker obeyed its production allowlist and semantic STOP, restored ALL five candidate paths (including removing its unshippable temporary helper), and reverified original31hashes and80library+4wire baseline. No fixed-progress GREEN,85testpass or five-scenario consumer is claimed. Full evidence `task20c2-progress-fix.md`.

SAME Oracle session resumed to resolve whether exact authoritative monotonic deadline preservation plus wire identity/action-progress proof is the correct contract, or a stable-wire-deadline production prerequisite is necessary. No arbitrary tolerance, assertion weakening, global clock workaround or out-of-scope projector edit is authorized. Implementation is paused until actual returned decision. Worker explicitly requested deep-high escalation; after the decision the bounded correction will use that lane, not silently repeat the failed lower lane. Overall WITHHOLD remains.

## Actual Returned Deadline Decision

SAME Oracle returned a definitive decision, high confidence: preserve exact authoritative monotonic deadline with a precision-aware wire contract. C7/C9 do NOT require bit-identical absolute projected UnixMillis across snapshots. `Turn.deadline: Instant` authorizes timeout/actions; each wire deadline is a presentation paired with its own `server_time`, and actions contain no client deadline. The observed1ms projection quantization predates the correction. A frozen absolute projection would require an unrelated generic timer/anchor redesign and is NOT authorized.

Required combined proof, not deletion of a deadline assertion:

1. Keep existing `close_intent_preserves_turn_deadline_and_timeout_progress` unchanged: whole Turn equality includes the exact Instant/generation/player/hand/turn, and original-deadline paused-time timeout still advances once.
2. Two real principals: A's subscribed socket receives Accepted(N+1) before its new intent StateChanged; B receives unsolicited N+1 without post-close snapshot/resubscription/native context refresh.
3. Exact equality for room/incarnation, hand, turn ID, acting player, recipient, actual phase and legal actions.
4. Checked subtraction for each projection: `remaining = turn.deadline - snapshot.server_time`; both valid and delivered_remaining <= original_remaining. No absolute equality, no arbitrary +/-1ms tolerance.
5. B's legal wire action uses ONLY delivered revision/hand/turn context and is accepted. Exact fixture receipt alone permits HandCompleted then RoomClosed at shared committed revision for both subscribers.

Only original five paths authorized: actor.rs, new close_progress.rs helper, room_close.rs, close_deferred.rs, room_close_consumer.rs. No nlhe_transport/clock/commands/DTO/schema/guard/FIFO/timeout changes. Restore post-dispatch new-intent detection, finalize immediate first, announce newly deferred intent once after ACK. Deep-high escalation will carry this settled proof contract and actual RED findings. Final C2gate remains WITHHOLD pending candidate GREEN/current fullQA and this SAME reviewer's final delta.

## Retained Correction And Final Review Recovery

Deep-high worker `bg_472a58f9` / `ses_e8b6e672effeW5l4gPXIcFeleC` ultimately timed out, but its actual five-path correction and completed121-line durable receipt survive. Parent read all five final paths, including the four-line actor change and new checked-remaining/context proof; product inventory is32paths(19tracked+13new), not an empty failed attempt. Evidence `task20c2-progress-complete.md` reports genuine one-case RED5.64s, GREEN0.56s/final0.81s,80library+5wire,unchanged exactnativeTurncase,consumer5,strictClippy/fmt/alltargetbuild and ownedcleanup. No full-backend current result or approval inferred from that report alone.

Independent final QA `bg_d74e6100` / `ses_e8a65f358ffeSCD0i2ynKWuJPa` now owns Cargo, source is frozen. Receipt `task20c2-final-qa.md` will be written incrementally and must explicitly finish all gates. Commit-plan writer edits only its own note in parallel.

The required original Oracle continuation was attempted and returned `Task not found for session: ses_e8b87cf96ffeQjCE5nOlXco6UM`. Therefore one SOLE ACTIVE replacement Oracle `bg_8f910d98` / `ses_e8a62f251ffe1UOSQdpR5UsPuF` is auditing final source with all original actual findings/clock decisions persisted above. This is an unavailable-session recovery, not a concurrent panel or a claim that the original reviewer resumed. Replacement must inspect actual core/proofs and complete QA, then independently run targeted5wire+exactnative+exactrebind+consumer only after QA releases Cargo. Until actual returned acceptance, WITHHOLD remains. No landing or C2 checkbox completion.

## Replacement Review: Static Production Pass, Terminal-Observation Test Finding

Replacement Oracle returned WITHHOLD/NEEDS EVIDENCE/High. It independently read all32candidateRustpaths, matched every SHA256 to the frozen QA snapshot and verified HEAD/index. Production satisfies the reviewed C2 contract statically, including the four-line unpublished-revision correction and chosen native/wire deadline proof.

At its single permitted final-QA read, that artifact was still IN PROGRESS, so it correctly ran no Cargo or consumer commands and did not poll. The QA worker later actually completed444backend/85focused/consumer5/two additional5-wire runs/strictClippy/fmt/build/239frontend+lint/type/build with stable32hashes; a separate optional rg name-enumeration failed because rg is unavailable. This tool absence is not a product test failure; resolve known-file enumeration through Read, no installation.

Concrete P1 proof-flakiness finding: progress helper reads HandCompleted then checks seat absence BEFORE it receives matching RoomClosed. HandCompleted is legitimately published before actor finalization; a multi-thread socket writer/client can observe it before member clearing. Product correctly clears before terminal enqueue, so the helper imposes an unjustified earlier barrier. Move the SAME membership-absence assertions after receiving/validating matching terminal in each subscriber loop, preserving completion-before-terminal and all checks. No production behavior or deadline changes required.

SAME live QA context `ses_e8a65f358ffeSCD0i2ynKWuJPa` now has explicit authorization for that ONE test-file block move and current complete revalidation, preserving other31hashes/config/index. It will append durable fresh results and explicitly release Cargo. Then resume SAME replacement reviewer for the final own5wire+exactnative+exactrebind+consumer checks and verdict. Do not start another reviewer or approve/commit from the static pass alone.

## All QA Complete; Reviewer Continuation Unavailable

QA actually completed the requested block move and fresh full matrix. Parent read current220-line `task20c2-final-qa.md` and exact terminal-first source delta. All85focused/444backend61suites/consumer5/twoadditional5wire/239frontend+lint/type/build/strictClippy/fmt/alltargetbuild pass,all32hashesstable,only helper hash changed to`2BD90C91264FD13E2F5A0100914C697F2F4D75D5EEB4AEA86BA65C1455BCB9A9`,other31/index/config/HEAD unchanged. Optional rg enumeration blocker resolved with Read. Cargo released, no QA resources left. Production actor bytes unchanged from the static pass.

Required reviewer continuation was attempted again in background and returned Tasknotfound. A materially different direct/foreground continuation timed out after30minutes without active OpenCode status. Exact session_read and read-only SQLite-part recovery for that session returned no retrievable result. Thus no independent own-check/final-approval result exists from that continuation; it is INCONCLUSIVE, never APPROVE. Plan Task20/C2 actually marked blocked on this access/harness gate, not a product/test failure. Do not repeatedly resume unavailable sessions or alter tool configuration.

One fresh sole-active final gate will verify the frozen candidate and write its actual checks/findings/verdict into a dedicated durable `task20c2-gate-final.md` BEFORE final response, preventing another lost handoff. It must independently inspect source/immutable prior audit+delta, run5wire/exactnative/exactrebind/consumer, verify hashes and only then approve or withhold. No concurrent panel, no bypass, no commit before actual durable verdict. All previous findings and settled contract decisions above remain authentic historical review evidence.

## Final Durable Gate Returned

Actual returned task `bg_b8f252f4` / `ses_e8a35c271ffeZrdyt81j9Staqr`, category deep-high independent reviewer, completed6m18s. Parent read the entire169-line durable artifact, not just a done claim. Reviewer independently read all32candidatefiles and adjacent invariants, compared every source hash with current QA, ran5wirecases/exactnative1/exactpre-drainrebind1 and five-scenario consumer, all exit0, then rechecked32/32hashes,HEAD,index/config and cleanup. Definitive APPROVE/HIGH/NoRemainingFindings was written only after all phases.

Both concrete findings are resolved: newly deferred intent publishes actionable revision after ACK while immediate terminal order stays unchanged; member-absence proof follows the validated terminal rather than imposing a completion barrier. Exact native deadline authority and checked non-extended wire remaining are preserved without clock/schema/guard changes or arbitrary tolerance. Current independent broad QA remains444backend/61suites,85focused,239frontend/10files,consumer5,repeatedwire and strictalltargetClippy/fmt/build/lint/typecheck,sourcefrozen.

No active reviewer or Cargo owner remains. No remaining QA resource. Rust LSP UNVERIFIED is a documented non-blocking compiler/Clippy fallback limitation, not a clean diagnostics claim. No DBdurability,Task21,UI,fullTask20 or intermediate-commit-state validation claim. Parent authorized exact-path atomic local landing only; no push or history rewrite.

## Actual Product Landing

Three new commits landed, in order: `6e577bf73d2ab1690221ea17d1813173d231b797` (core/direct tests27), `59bc8fb6e1c5f07044bacbc0a6ae1dc816761ab4` (integration4), `bbc4342911775d2b4babf8054d1c3062e7e13f98` (consumer1). Own landing receipt records staged/fulldiff/whitespace/identity/trailer checks, exact commit path sets, source32/32hash preservation and empty index. Parent independently reran log, product status and explicit13newpath ls-files checks; all matched and product scope was clean. No product bytes changed after approval. Evidence-only landing is separate; parent20 remains open.
