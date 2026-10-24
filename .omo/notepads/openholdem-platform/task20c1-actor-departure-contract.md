# Task20c1 Native At-Rest Departure And Succession

Basee235a31,MAIN. Actual Oracle decision is task20c-ownership-boundary.md; engine release prerequisite is approved/landed b0ee0bb. Goal: one real authenticated ActorHandle::depart_between_hands(&RoomHandle) command, exact native receipt and deterministic persistent role transfer. No wireleave,midhand fold/all-in/disconnect/expiry/rebuy or empty30spolicy yet.

## Required Before-Coding Scenarios

1. Record checked admission chronology in lobby Member/Members and running ActorMember/RoomActor. Actual creator/admission success assigns it; idempotent/rejected join does not advance or reset it. Attach preserves chronology, and sole-admin settings replacement does not reset role/order/counter.
2. Native command carries existing SessionLease from RoomHandle plus reply, never caller PlayerId/successor. Actor rechecks exactroom/member/auth, rejects live/pending/invalid between-hand state. Sole-member departure is typed WouldOrphanRoom with all state/fence unchanged.
3. For departing admin, server excludes self and chooses oldest live authenticated room-subscriber principal,otherwise oldest held seat; stable seat index breaks chronology ties. Deliberately reverse UUID vs join order; test connected-over-older-held and held fallback. Non-admin self-departure does not change incumbent role.
4. Successful receipt contains exactly one new revision,current admin and released exact SeatBalance. Engine.release removes only own ready seat; checked circulating subtraction/publication/role updates are coherent. No success receipt on invariant/publication failure; actor stops rather than exposing half-mutated authority. Removed SeatLease drops outside owner guard and BEFORE accepted native receipt.
5. Actual role handoff: old admin controls denied,new admin pause/start/control accepted,owner seat metadata/room WS/admin_id agree. Old principal can reserve another room after success,without duplicate cashout or target-selection authority. Foreign/expired/nonmember/orphan and repeated departure reject without normal mutation.
6. Post-commit departure preserves last_result/previous anchors and excludes departed player from next deal; pending departure cannot discard frozen outcome. Exact fixture acknowledgement is not DB durability evidence.

## Surfaces And Bounds

- New direct actor cases belong in backend/tests/room_departure.rs with small existing-style support modules and narrow internal tests for tie/overflow/fatal publication cases as needed. Exact new target command: `rtk cargo test --locked --manifest-path backend/Cargo.toml --test room_departure` must execute nonzero cases.
- Actual public ActorHandle/native receipt plus authenticated subscriber observations: `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_departure_consumer`. Explicit owned socket/server/actor or runtime/auth/DB teardown, and no fake wireleave/DBsuccess claims.
- Reuse current subscriber-connected predicate for both metadata and selector; no copied mutable connection authority. Pure internal selector is okay ONLY with the real departure producer/consumer path,not a dead hook.
- Precompute checked arithmetic and remaining-seat facts before irreversible release where possible; preserve one actor mutation path,hold no guard across await/network/projection,drop removed auth lease after coherent publication. Unexpected engine/publication invariant failure is actor-fatal/no accepted receipt.
- Generic GameEngine/RoomGame release is already present; do not reconstruct NlheGame or expand engine/solver algorithm again. No new semaphores/cache/DB authority/DTOshape. Native orphan error maps existing protocolerror if exhaustive codec mapping requires it,not a new client claim opcode.
- Fullbackend/fmt/strictClippy/lockedbuild,frontend regression,changed-path diagnostics and independent gate follow implementation. Source files <=250pureLOC/functions<=100; extract real touched responsibilities if needed. Single-checkout,oneCargo target,rtk,dynamic native Git invocation,no commits by executor.
