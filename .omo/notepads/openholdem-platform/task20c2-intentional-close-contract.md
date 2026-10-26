# Task20c2 Intentional Room Closure

Verified C2 implementation contract. Final durable independent gate APPROVE/HIGH and product landed6e577bf/59bc8fb/bbc4342; see task20c2-gate-final.md and task20c2-product-landing.md. Follow actual fresh Oracle terminal decision in task20c-architecture.md,not the original unretrievable consultation. Historical WITHHOLD findings/corrections and inaccessible Oracle continuations are recorded honestly in task20c2-review.md. Final gate is an explicit deep-high replacement,not a successful final Oracle continuation. ParentTask20/full21/actualDB22 remain open.

## Outcome And Scope

Authenticated current admin requests close through the actor. Healthy explicit room subscribers and a non-subscribed close requester receive their acceptance/terminal messages without actor Drop or membership validation discarding them. Active/pending hand closure waits for exact success; completed result precedes terminal. Fatal/auth failures remain failclosed. Existing socket remains usable for hub/new-room traffic after intentional retirement.

No DB success fabrication,wireleave/full21membership/empty30spolicy,retries/coordination22,UI or protocol-schema expansion. Existing RoomClosed already contains room/incarnation/revision and is critical FIFO.

## Required Invariants

1. One CloseIntent stores checked accepted revision and at most one weak requester; duplicates reject,live/pending request acknowledges intent but does not close. Only current admin/session/member can request; no public IDs confer authority.
2. Close pending rejects new starts/settings/admissions/pause/resume/furtherclose while allowing actions/timeouts needed to settle plus snapshot/subscription. Published phase stays actual playing/settling. Later C8failure-resume seam must permit IDENTICAL frozen-outcome retry without resuming play or cancelling intent.
3. Exact successful receipt calls engine commit and publishes HandCompleted FIRST. Wrong/stale/failed/missing receipts never finalize. Immediate terminal uses accepted revision; deferred terminal shares the later committed transition revision with completion. Overflow is checked,neverwrap/fabricated completion.
4. Finalizer closes256slot inbox and drains/rejects already accepted messages without await,including newC1Depart/newsettings commands. Reject wire requests with critical CommandResult; drop pending/racing admission SeatLeases. No actor waits for a writer.
5. Distinct OwnerState::IntentionalClosed{revision} contains no seats/leases/port/engine/admin authority. Deduplicate bounded subscribers+requester,mark exact bindings Closing,transition owner,clear members outside owner lock,then atomically enqueue RoomClosed and retire eachbinding. Membership fence is gone BEFORE terminal is readable.
6. Delivery binding Active/Closing/Unbound handshake and intentional tombstone permit already-authorized queued ACK drainage,including unknown non-subscribed bound deliveries. Do not make actions implicit subscriptions or close entire OutboundQueue. Bind new room only with old terminal FIFO preserved.
7. Only COMPLETED normal intentional finalization may skip Drop delivery shutdown/preserve tombstone. Cancellation/fatal/invariant/poison/expiry/revocation keep Stopped/failclosed behavior. One slow/poisoned/expired recipient must not kill healthy peers; no unbounded spill/retry/history.
8. No synthetic closed RoomSnapshot/nonnullableadmin workaround. After terminal,old snapshots/join failRoomUnavailable; lobby capture sees closed0/remove and normal runtime retirement removes registry/code. Zero-member trusted close activation stays21.
9. Newly accepted deferred close must publish its new required action revision as one ordinary StateChanged update AFTER the acceptance ACK is queued. Preserve actual phase/hand/turn/deadline, no implicit subscription, and no repeated intent announcement on later messages. Immediate close keeps ACK then terminal without that extra ordinary update. Active peers must act from actually delivered context, not require an undisclosed native snapshot refresh.
   Deadline preservation means exact authoritative monotonic Turn/Instant (existing whole-Turn plus original-timeout proof). Wire projections must preserve exact turn identity and present non-extended checked remaining time relative to each snapshot's own server_time; absolute UnixMillis need not be bit-identical because the existing projector samples presentation time anew. No arbitrary tolerance, timer/anchor redesign, guard relaxation or post-close context refresh is permitted. Actual same-reviewer decision is recorded in task20c2-review.md.

## Binary Proof Surfaces

- Direct delivery tests: queued ACK drains on intentional marker/rebind; fatalStopped/missingmembership/poison/expiry/revocation drainnothing,ordinarymutexcontentiondoesnotdisconnecthealthy.
- Actor tests: immediate/deferredactive/pendingclose,wrongreceiptno terminal,exactcompletion->closed,revisionoverflow,queuedwire/admission/depart/settings replies and provisional lease release.
- Actual WS subscribed ANDnon-subscribed requester: acceptance,optionalHandCompleted,RoomClosed;no unwanted ordinary subscription;current membership already gone at terminal.
- Same WS retains lobby,old snapshot fails,new room subscription works after terminalFIFO. Slow32criticaloverflow closesonlyslow endpoint,healthy receivesallcriticalevents.
- Two real principals prove deferred-intent publication: requester ACK before update, acting peer receives accepted revision with unchanged turn/deadline and submits a legal wire action from that delivered context without resubscription/native refresh; exact completion still precedes terminal.
- Public native/library/real-WS consumer with exactoutput and owned socket/server/runtime/auth/DB teardown. Fullbackend/frontend/lint/build/format and changed-pathdiagnostics+independentgate before landing.
