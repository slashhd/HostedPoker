# Task20b1 Independent Gate Review

Verdict: **APPROVE**, high confidence. No blockers.

Oracle bg_f14704be / ses_e95568b05ffe2Bb31ffG8Ol8PE completed in3m00s. Parent persisted this faithful receipt from the read-only reviewer's returned text. Scope: only settings-authority/publication prerequisite from f4a3524bf22f7d757b42b7e73125c856c6d60359; actual settings editing and parent Task20 remain incomplete.

## Audited Criteria

- Existing owner mutex holds RoomOwner settings and lifecycle state, initialized during creation (ownership.rs:27,creation.rs:98).
- Attachment constructs the engine from the same guarded settings, initializes actor settings, and transfers only OwnerState (actor.rs:74).
- Running admission, deadlines and wire facts use actor settings, not publication (actor_members.rs:23,actor_state.rs:175,actor_transport.rs:46).
- Owned RoomHandle.settings snapshot checks valid session and reports poisoned mutex as typed Unavailable (handle.rs:102).
- Settings/seats/circulating publication occurs under one owner guard; notification follows release (actor_members.rs:64).
- Drop and runtime retirement preserve published settings and change only lifecycle state (actor.rs:193,runtime/ownership.rs:25).
- Lobby reply captures settings/count/phase in one actor dispatch; lobby/stopped equivalents copy under one guard. Encode consumes owned observation rather than rereading newer publication after await (actor_state.rs:30,lobby.rs:78).
- New regression deliberately distinguishes old and new names, capacity, timer, occupancy and phase rather than pinning prose (lobby/tests.rs:11).
- No owner guard crosses await, notification, projection or registry/runtime lock. Codec/transport match migration is mechanical (codec.rs:95).
- RoomGame,NLHE,solver services,manifests,protocol schemas,frontend and E2E are unchanged. No existing test assertion changed; no new lock or settings mutation path.

All criteria PASS. Complete11path diff and adjacent callers directly audited, including the untracked new test module. Index remained empty; unrelated .omo/.playwright-mcp metadata preserved.

## Independently Reproduced

1. Exact held-observation coherency regression: exit0,1passed,53filtered.
2. Focused migration suite (lobby_api,room_actor,room_admin,room_admission,runtime_rooms): exit0,49passed =17+12+9+8+3.
3. `room_admin_consumer`: exit0 on actual authenticated WS/public-handle surface. Source/return path confirms socket close, server/actor abort+join, seat release, auth shutdown, DB-pool close and fixture drop.
4. Diff whitespace check: exit0; final scoped status exactly10modified WS files plus new `backend/src/ws/lobby/tests.rs`, no other product changes.

Parent broad gates (384backend/56suites,239frontend,fmt,all-targetClippy,lockedbuild and other two consumers) were audited as literal receipts, not claimed independently rerun by this reviewer.

## Limits

Only this prerequisite is approved. Prepared settings replacement, ownership transfer, close, wire controls and Task20 completion remain open. Trusted example receipts do not prove real DB durability. Rust LSP remains unavailable after timeouts, not clean. No reviewer source edits, staging, commits, configuration or worktree changes.
