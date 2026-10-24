# Task20c Ownership Activation Boundary

Actual readonly Oracle consultation: bg_649ede0c / ses_e917c24f5ffeA7wMTD0lSwGW1C,5m20s. Confidence high. Parent persisted returned decision immediately. This is architecture, NOT implementation or gate approval.

## Chosen Boundary

Explicitly pull forward a minimal between-hand SELF-departure kernel. A trusted proof/system-hook foundation has no real producer until21 and would leave unreachable infrastructure; a pure selector alone cannot truthfully satisfy20transfer. Native `ActorHandle::depart_between_hands(&RoomHandle)` is immediately callable, capability-bound and accepts neither departing PlayerId nor successor. Wire leave and full membership remain21.

1. Record internal checked presence_order and next_presence_order in lobby Member/Members and running ActorMember/RoomActor. Assign only after successful creator/admission validation, preserve through attach and settings replacement. Never infer from UUID-keyed maps.
2. Add Message::Depart{session,reply}; the RoomHandle supplies existing room/session capability. Actor reauthorizes that principal, not any client-selected departure/successor ID.
3. Require no pending outcome/turn/current actor and a true between-hand phase:Waiting,committed ResultDisplay,or administration-paused equivalent. Reject playing,settling,persistence-failed,pause-requested-active without mutation.21owns fold/all-in/deferred release/disconnect/expiry.
4. Exclude departing member; prune dead weak subscribers; connected means a live authenticated room subscriber for that principal. Choose minimum(connected-class-first,presence_order,seat_index), neverUUID. If none connected, same order over held seat leases. Only actor chooses and persists successor authority.
5. Add minimal generic RoomGame::release(player)->SeatBalance with atomic rejection, exact released stack/inventory and next-hand seat removal. NlheGame finds stable seat and calls NlheState::set_seat(seat,None), NEVER reconstructs the game: previous positions and last_result are separate retained state.
6. Precompute checked revision/circulating subtraction; release engine seat; set exactly one successor admin; remove departing ActorMember; publish settings/seats/value/role coherently as one revision. Publish ordinary room/lobby changes, retain removed member until publication, then drop its SeatLease BEFORE accepted DepartureReceipt{revision,admin,released_balance}. Publication/invariant failure has no accepted receipt and is actor-fatal.
7. Do NOT introduce empty20state. Sole-admin departure returns distinct WouldOrphanRoom rejection with role/revision/engine/lease/publication unchanged.21later releases final seat, owns30s authority-free empty policy and invokes intentional-close finalizer through trusted system path; no invented admin or nullable/synthetic closed RoomSnapshot.

## Evidence Seams

- handle.rs:41 and actor.rs:26 currently have UUID-keyed membership but no chronology.
- actor_transport.rs:66 already derives connectedness from authenticated weak room subscribers; snapshot requires one admin at48.
- game.rs:34 has admission/balance but no release. NlheState state.rs:91/126 rejects unresolved dealt-seat removal while retaining enclosing state, previous anchors and last_result.
- auth/leases.rs:55 and auth/sessions.rs:161 release the seat fence by final strong marker drop.
- actor_settings.rs:105 preserves member roster during configuration replacement, so chronology/role must not reset.

## Binary Proofs

1. UUID ordering opposite admission order; oldest connected,connected-over-older-held,oldest-held fallback,lower-seat tie.
2. Join before and after attach; chronology preserved. Sole-admin settings replacement then admissions does not reset ordering/role.
3. Real authenticated subscribers and native departure: one revision,actual admin-bit handoff,old controls denied,new controls allowed; foreign/non-admin callers cannot name or influence successor.
4. Departure after committed display: exact released stack/inventory/circulation,retained frozen last_result/previous button anchors,departed seat excluded next deal.
5. Old principal's seat fence reusable only after accepted receipt.
6. Playing/settling/orphan rejection is mutation-free; no empty/transient private snapshot.

## Decomposition And Honest Claims

Implement the generic engine release primitive with its direct tests as a separately compiling prerequisite, then real actor chronology/self-departure/succession using that primitive. This is an explicit minimum21prerequisite pulled forward into20, not full21implementation or a hidden dependency cycle.

20may claim deterministic actor-native transfer for explicit at-rest self-departure. It may NOT claim wireleave_room,disconnect transfer,120s held-seat expiry,rebuy,mid-hand fold/all-in semantics or empty-room closure.21depends on and composes this kernel. Future wireleave integrates the separate Delivery retirement handshake so its acknowledgement can drain after membership release; current Native boundary needs no delivery redesign.
