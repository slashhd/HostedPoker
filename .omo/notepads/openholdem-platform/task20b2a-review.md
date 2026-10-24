# Task20b2a Independent Gate Review

Verdict: **APPROVE**, high confidence. No blockers.

Oracle bg_12bfb8db / ses_e94635f48ffe7ZL76TfwEPDpfj completed in4m04s. Parent persisted this faithful receipt from the read-only reviewer's returned text. Scope: generic guarded prepared actor replacement only, from3fd388e2226470453c18a11568b876169b29bfce. Parent20remainsopen.

## Criterion Audit

- Exact incarnation is checked before enqueue; actor dispatch revalidates live session, membership/current admin, sole member, no lifetime hand marker/turn/current actor/pending outcome (mailbox_settings.rs:14,actor_settings.rs:21). Engine phase rather than administrative overlay permits pre-first-hand paused replacement without resume.
- PreparedSettings privately owns checked configuration and a one-shot trusted factory. Only the sole admin's initial stack/inventory/circulation are recomputed, retaining principal/user mapping/index/admin/lease; no DB/stats/second-grant path (prepared_settings.rs:4,actor_settings.rs:53).
- Checked revision, candidate construction, freshWaiting/noactor/nopending, exact balances and publication are completed before owner locking. Running state is checked before a no-fail atomic engine/settings/circulation/revision/publication swap. Old engine drops after guard release; stopped-owner rejection releases the later-declared guard before candidate destruction (actor_settings.rs:79,125).
- Full/closed/unsent/queued-actor-drop resource release and cancelled accepted replies with two whole FIFO replacements are covered; dispatch mutates before attempting reply send (settings_mailbox.rs:35,87,actor_state.rs:30).
- Admission, turn deadlines, wire facts and owned lobby observations read actor authority coherently. No new lock, poker branch, RoomGame expansion, protocol producer change or wire UpdateSettings acceptance (actor_members.rs:23,actor_state.rs:185,actor_transport.rs:46).
- First-hand marker is tested independently with one member/freshWaiting engine. Poisoned publication, exhausted revision, reduced capacity, generic factory/balance failures, stale preflight, pause, foreign/non-admin/expired authority, active/pending/committed contexts and cancellation are covered. Recovered timer test awaits its exact settlement event and distinguishes new25/50blinds from old10/20; no old assertion weakened.

All16changed Rust paths were directly read, including six tracked modifications and ten untracked paths. Worktree was intentionally dirty and source status stayed unchanged during review. No source edits or commits by reviewer.

## Independently Reproduced

1. `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test room_settings_updates`: exit0,8passed/0filtered/1.12s.
2. `rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --lib ws::actor_tests::settings_tests`: exit0,4passed/54filtered/0.57s.
3. `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_settings_actor_consumer`: exit0. Literal receipt:

```text
cleanup: socket closed=true, server joined cancelled=true, actor joined cancelled=true, seat released=true, auth stopped and DB pool closed=true; temporary fixture dropped
public ActorHandle settings replacement: authenticated WS settings/grant/admin/phase and public lobby agree; denied edit unchanged; new admission, 15s deadline and 25/50 blind debits verified; wire UpdateSettings remains disabled
```

4. Pre/post process probes: no active Rust build/test/owned consumer processes. Read-only diff whitespace check against3fd388e exit0.

Parent receipts (not independently rerun in this review):396backend/57suites,239frontend,fmt/all-targetClippy/lockedbuild and frontend lint/typecheck/build. All16LSP+followups timed out: UNVERIFIED,notclean.

## Explicit Limits

Consumer proves public ActorHandle mutation, authenticated room WS and readonly registry lobby coherence. It does NOT prove production RoomService custom preparation, HTTP/live-lobby subscription update flow, wire acceptance or real durable DB settlement. Those, transfer, close and Task22/UI remain deferred. Earlier RED temp cleanup warnings remain in recovery/surface evidence; GREEN cleanup does not erase them. Parent should persist this approval, commit the frozen checkpoint and advance only the next bounded increment.
