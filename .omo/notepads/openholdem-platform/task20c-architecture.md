# Task20c Architecture Consultation Recovery

## Outcome: INCONCLUSIVE

The completed Oracle consultation's final text could not be retrieved. This note records retrieval evidence only; it does not reconstruct or decide architecture.

### Requested session provenance

- Platform/role: Oracle architectural consultation, read-only.
- Session: `ses_e94486d00ffe01QtgCldUIGZhX`.
- Background task: `bg_90d6fa18`, reported completed after 10m08s.
- Expected topic: presence chronology and ownership transfer, trusted departure versus21, plus intent-close terminal ACK/delivery/inbox/auth semantics.
- This was an architectural consultation, not a gate approval.

### Read-only recovery attempts

1. Used the coding-agent-sessions skill's OpenCode session finder against the exact session ID: `python "C:\Users\leovo\.cache\opencode\packages\oh-my-openagent@latest\node_modules\oh-my-openagent\dist\skills\coding-agent-sessions\scripts\find-agent-sessions.py" read ses_e94486d00ffe01QtgCldUIGZhX --platform opencode`. Result: `count: 0`, `results: []`.
2. Searched only the exact session-ID filename pattern in the known user-local OpenCode roots `~/.opencode`, `~/.local/share/opencode`, and `~/.config/opencode` using a readonly Python glob check. Result: no matching artifact.
3. Searched the current project's `.omo/notepads/openholdem-platform` notes for the session ID, background ID, and distinctive topic terms. The only match was `resume-20261023.md:104`, which confirms the session/task IDs and the scope, and explicitly says not to implement decisions before the actual result. It contains no final response.

The provided `bg_output`/`session_info`/`session_read` retrieval paths were reported as unusable (`TaskNotFound`/`[object Object]`); no such calls were repeated. The above two materially different readonly recovery strategies yielded no final text. No architecture is inferred from the prompt or handoff summary. Stop recovery here.

## Fresh Narrow Terminal Consultation: Decision Returned

The original recovery remains INCONCLUSIVE. A NEW, narrower Oracle consultation actually returned its design: bg_1262db3f / ses_e919e88eeffe5LaLJwmFfR0dIL,6m36s. Confidence high. This is architectural advice, NOT a gate approval or implementation receipt. Parent persisted the returned decision immediately.

### Chosen Mechanism

Use a distinct `OwnerState::IntentionalClosed { revision }` authority-free tombstone plus a small per-Delivery retirement handshake. Delivery retirement alone cannot cover every non-subscribed bound delivery whose queued acknowledgement currently depends on a late `room.seat()` check. No seats, leases, engine view, transport port or copied administration authority belong in the tombstone.

1. Actor-owned CloseIntent stores accepted revision and at most one weak requester delivery. Current admin authorization, checked single revision increment, duplicate-close rejection and immediate acceptance acknowledgement. Active hand or pending outcome defers actual closure.
2. While close is pending, allow only actions/timeouts needed to finish the active hand and snapshots/subscriptions. Reject new starts, settings, admissions, pause/resume and further close attempts. Close dominates pause but does not replace playing/settling public phase.
3. Exact successful storage receipt commits the outcome and publishes `finish_transition(..., HandCompleted)` FIRST; only then finalize closure. Wrong/stale/failed/missing receipts never finalize. A trusted fixture acknowledgement is ordering evidence only, not Task22durability.
4. Finalization synchronously closes the256slot receiver and drains already accepted messages without await, replying Closed/RoomUnavailable. Drained AdmissionRequests and racing failed sends release their provisional SeatLeases; drained wire commands get rejected critical CommandResults at final revision.
5. Deduplicate bounded recipients: up to512explicit subscribers plus the close requester. Mark each matching delivery binding Closing, transition owner to IntentionalClosed, then clear actor members to release actual seat leases BEFORE any RoomClosed can be read. Atomically enqueue RoomClosed and retire the exact binding. No implicit subscription.
6. Return actor normally. Only completed intentional actor Drop/Retirement preserve tombstone and terminal deliveries. Fatal/cancelled/poisoned/invariant paths continue to set Stopped and close as today.
7. Normal runtime retirement removes registry/code entries. Lobby traffic stays usable; old room commands fail; retired connection can bind a new room, with new frames behind queued old critical FIFO.

### File-Owned Boundaries

- ownership.rs: intentional terminal state; seat/occupancy/admission still fail there.
- New bounded actor_close.rs: intent/readiness, bounded inbox rejection, recipient deduplication, membership release and terminal publication.
- actor.rs/admin.rs/actor_state.rs: close state/authorization/restrictions and normal-vs-fatal Drop; exact HandCompleted-before-finalization invocation, no large new state-machine body in actor_state.
- actor_transport.rs/transport.rs/commands.rs/mailbox.rs/codec.rs: route Close and retain non-subscribed requester. No implicit room subscription.
- delivery.rs: Active/Closing/Unbound binding lifecycle. Old active binding may drain only for IntentionalClosed; Stopped, missing live membership, poison, expiry and revocation remain failclosed.
- runtime/ownership.rs: preserve intentional tombstone while retiring registry/code.
- outbound.rs/connection.rs/protocol events: no semantic rewrite or schema change; RoomClosed and acknowledgements already critical FIFO. Do NOT close the entire outbound queue, since socket must remain usable for lobby/new room.

### Revision And Snapshot Invariants

- Immediate RoomClosed revision equals accepted close revision.
- Deferred intent gets its own revision; exact committed transition gets a later final revision shared by HandCompleted and RoomClosed.
- Overflow before accepting close leaves state unchanged. Overflow during commit is fatal Stopped, never fabricated completion/RoomClosed.
- Never emit synthetic closed RoomSnapshot. Before finalization snapshots remain playing/settling; terminal order is HandCompleted then RoomClosed. Later snapshots fail RoomUnavailable.
- Terminal overflow closes only the slow delivery: no eviction, retry, spill, replay or actor wait on network.
- Zero-member closure is NOT introduced: current closure requires live admin. Future Task21empty-room policy invokes the finalizer through trusted system path, never nullable admin snapshots.

### Binary Proof Sequence

1. Delivery: intentional tombstone drains queued acknowledgement and permits new binding; Stopped/poison/revocation/expiry drain nothing.
2. Actor: immediate and deferred active/pending close; wrong receipt stays settling, exact receipt orders completion before terminal.
3. Internal barrier fixture: Close followed by accepted wire/admission messages rejects their acknowledgements, releases provisional leases and never waits for writer.
4. Actual subscribed WS: acceptance, optional completion, then RoomClosed; seat authority gone when terminal observed.
5. Actual non-subscribed close requester: acceptance and RoomClosed, but no ordinary room updates.
6. Same socket: lobby continues, old snapshot fails, new room subscription succeeds only behind terminal FIFO.
7. Failure/pressure: fatal Drop emits no RoomClosed; poisoned/revoked delivery cannot affect healthy clients;32critical-frame slow client closes on terminal overflow while healthy client receives ordered sequence.

Root integration constraint from normative C8, not an extra Oracle claim: when the later typed persistence-failure/resume seam is implemented, a pending close must not prevent resume from retrying the IDENTICAL failed frozen outcome. That retry does not resume gameplay or cancel close intent. Actual DB coordinator stays Task22. Presence chronology/ownership-transfer design was outside this fresh narrow consultation and remains separate.
