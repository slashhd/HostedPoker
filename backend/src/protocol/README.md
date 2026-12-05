# Version 1 transport contract

## Generate and verify the protocol

The [generated TypeScript types, JSON schemas, and fixtures](../../../frontend/src/types/generated/)
are derived from the Rust wire types. After changing a wire type, run these
commands from the repository root and include the generated files in the same change.

```sh
cargo run --locked --manifest-path backend/Cargo.toml --example export_protocol
cargo test --locked --manifest-path backend/Cargo.toml --test protocol_contract
npm --prefix frontend run typecheck
npm --prefix frontend run test
```

`dto`, `events`, and `errors` define the wire types. Schemars produces JSON
Schema Draft 7. The TypeScript generator uses ts-rs to produce branded, deeply
readonly types. Sorted declarations and fixed fixtures make output
deterministic. Generated files use LF even on Windows. The generated-folder
Biome configuration disables reformatting and keeps linting enabled.

## Message format

Every message has `protocolVersion: 1` and a `type` discriminator. Both Rust
request parsers and the frontend validators report `PROTOCOL_MISMATCH` for an
unsupported numeric major version, otherwise `INVALID_MESSAGE` for malformed
input. Unknown fields are rejected at every object level. Nullable fields are
required and use explicit JSON `null`; for example, automatic payment sends
`paymentSelection: null`. `toAmount` is the total current-street commitment,
not the additional debit.

Public identity values are canonical lowercase hyphenated UUIDs, not credentials.
The authenticated principal is supplied outside client commands. Chips, signed
per-hand net results, counters and revisions are canonical decimal strings with
checked domain limits. Counts are bounded u32 JSON numbers. Frontend consumers
may convert validated exact strings with `BigInt`, never `Number`.

Use [the frontend protocol parsers](../../../frontend/src/types/protocol.ts) to
parse decoded JSON of type `unknown` into generated types. Ajv validates without
coercion, default insertion or field removal. Invalid payloads are not echoed
in validation errors. The service and transport layers handle endpoint routing,
authorization, password policy, room cross-field validation, and size limits.

## Room snapshots

`RoomAdapter<E>` must receive `Engine::View` only after recipient projection.
There is no engine-state serializer or blanket conversion to `RoomSnapshot`.
Public seats have no hole-card fields; private cards exist only in the recipient
view and approved showdown reveals. Actual reveal timing and durable settlement
publication remain engine/actor responsibilities. `room_updated.changeKind`
distinguishes ordinary coalescible `state_changed` from critical FIFO
`hand_completed` and `hand_started` events.

## Lobby message format

WebSocket `lobby_snapshot` and `lobby_updated` carry `part`, not a whole
`snapshot`. Each part has the same canonical `revision`, zero-based `partIndex`,
`partCount` (1-128), `totalRooms` (0-128), and ordered public `rooms` (at most 128).
An empty lobby is one empty part. HTTP `rooms.snapshot` remains a whole
`LobbySnapshot`, unchanged.

Build one `ws::lobby_parts::LobbyBatch` from an immutable complete snapshot and
`LobbyEvent`, then call `OutboundQueue::try_push_lobby`. Packing measures full
serialized UTF-8 events against 65536 bytes, conservatively reserving maximum
part-index/count digits. Admission serializes the entire bounded set before
changing the queue; insufficient space leaves all 32 slots and existing critical
FIFO order untouched. No lobby history or spill queue is retained.

`frontend/src/types/lobby.ts` exposes `LobbyAssembler.accept(unknown)`, which
validates generated events and returns a whole snapshot only upon completion.
Out-of-order parts are sorted by index; consistent duplicates are idempotent,
conflicts/duplicate room IDs/count mismatches reject. A newer revision replaces
the incomplete set, not the last published snapshot. Call `reset()` on connection
replacement or disconnect before accepting a restarted server's revision zero.
Inputs are cloned on admission and returned snapshots are detached copies, so
consumer mutation cannot rewrite the retained publication or duplicate evidence.
Only the current part set and last complete snapshot are retained.

The Rust `lobby_wire` integration test builds 128 validated large-room summaries,
fails a whole-set enqueue against 31 acknowledgements without changing them, then
drains real serialized queue frames. `frontend/src/types/lobby-wire.test.ts` runs
that Rust producer and reconstructs the exact HTTP snapshot with the real assembler
for ASCII, four-byte Unicode and escaped-control names in automatic/custom modes.
This verifies that the frontend can assemble the server's serialized parts.

## Player views and settlement

`NlheState::project_for` builds the NLHE allowlist before `nlhe::encode_view`
adapts it into these existing DTO components. Only dealt recipients receive
their own cards; only the current actor receives legal actions. Undealt
reservations receive neither. A contested terminal hand reveals all non-folded
participants only after its five-card board is complete; a fold win never
reveals the winner's cards to other recipients.

`RoomSnapshot.blinds` is required and nullable: `null` without a hand, otherwise
`{ small: SeatIndex, big: SeatIndex }`. These public physical seat indices come
from the dealt hand's authoritative positions, including short all-in blinds;
heads-up the button is the small blind. Each new hand supplies its own roles.

`RoomSnapshot.potInventory` is required and nullable. A physical hand publishes
the exact held chips, including unmatched contributions. It is null for numeric
hands, before dealing, and after the matching settlement commits. Numeric pot
layers still determine eligibility and award values.

The engine retains a separate card-free `CommittedResult`, updated only by an
exact successful `commit_outcome`. It survives the next hand's start and pending
settlement without retaining old private cards, account mappings or prepared
outcomes in the public projection. Pending views retain unawarded balances and
held commitments, not prepared end stacks or awards. Room authorization, public
display metadata, turn IDs, deadlines, pause and persistence-failure overlays
remain the room owner's responsibility. A failure overlay must preserve those
pending balances and the last acknowledged result, never publish a pending
outcome. These projection/adaptation APIs do not implement room admission or
claim durable storage success themselves.

The committed JSON fixtures are serialization boundary vectors, not playable
room configurations. They intentionally include values above JavaScript's safe
integer range and above normal room buy-in limits. The `fixture-only` CSRF value
and `fixture-only-password` strings are synthetic examples, never usable sessions
or application credentials.

## HTTP endpoints and authorization

Use these routes from `api::router` to manage sessions and discover tables.

| Method and path | Purpose |
| --- | --- |
| `GET /api/v1/session` | Read or establish a browser session. |
| `POST /api/v1/auth/register` | Create an account and sign in. |
| `POST /api/v1/auth/login` | Sign in to an existing account. |
| `POST /api/v1/auth/guest` | Start a guest session. |
| `POST /api/v1/auth/logout` | End the current identity session. |
| `GET /api/v1/me/stats` | Read the signed-in account's saved statistics. |
| `GET /api/v1/rooms` | Discover tables listed in the lobby. |

Mutations use the corresponding generated `RestRequest` variant, the exact
configured Origin, `application/json` (optionally `; charset=utf-8`), the session cookie and
`X-CSRF-Token`. Bodies are limited to 16 KiB. Unknown fields, endpoint/variant
mismatches, query parameters and duplicate sensitive headers are rejected.
Responses are JSON with `Cache-Control: no-store`.

### Room discovery and entry

`ApiState::new(registry, policy)` reuses the registry's shared auth and database
owners. Room discovery requires a live registered or guest session, not a seat.
It returns the existing whole `rooms.snapshot` DTO, including protected rooms
with `locked: true`, never passwords, hashes, recipient views or game payloads.
Lobby membership is read under the room owner; running-room occupancy and phase
are queried through its bounded actor mailbox, including actors without WS
transport. Closed owners report zero seats and `closed`. Reads fail rather than
substitute stale metadata if an actor is unavailable. The registry lock is released
before acquiring room locks, and no owner guard crosses an await. Captures share
the existing 128-job budget and have a five-second overall actor-read deadline.
Revision is a checked canonical decimal capture sequence, not a room revision
or retained history; rooms are ordered by code. Each actor supplies its current
serialized observation, not a simultaneous transaction across independent rooms.
Room mutations are composed explicitly with
`api::router(state.clone()).merge(api::room_mutations::router(state, rooms))`.
The mutation router exposes
`POST /api/v1/rooms`, `/api/v1/rooms/join-by-code`, and `/api/v1/rooms/{id}/join`.
All require a live registered/guest session and the existing constant-time CSRF
policy. They return `joined_room` with the actual room and incarnation IDs,
without rotating credentials. ID admission requires path/body agreement and
resolves the current lifetime through the same password, capacity, rate and
server-wide seat checks as code admission. Rejoining never resets a stack.
Custom templates retain exact counts even with visuals disabled; numeric mode
requires disabled visuals. Existing checked room settings validate all bounds.
Only the discovery router installs the shared `/rooms` method fallback, avoiding
conflicting Axum method fallbacks when merged. Compose the existing WS router
with the same registry for live discovery; the HTTP routes themselves do not
install subscriptions.

## Lobby subscriptions

On `/ws`, after the CSRF hello exchange, `subscribe_lobby` delivers a fresh complete multipart
`lobby_snapshot`, followed by its accepted command result at that capture's
revision. Repeated subscriptions keep their individual acknowledgements. Public
creation, admission, actor-phase and retirement changes trigger complete
`lobby_updated` sets; unchanged public content is not republished. These are
serialized actor observations, not a simultaneous transaction across rooms.
Push only checks the retained session lease: it never authenticates the observer
or renews idle expiry. Revoked/expired deliveries close independently.

One lazy producer per registry coalesces change notifications. Subscriber slots
are weak and bounded at 512, with at most 16 pending plus in-flight subscription
commands per delivery. Captures make at most four attempts, separated by
100/200/300 ms, each retaining the existing five-second actor-read deadline.
Capture failure rejects pending commands with `ROOM_UNAVAILABLE`; when there
are no pending commands it sends a typed error instead. A failed initial
subscription is not established. An already initialized subscription survives
transient capture failure, including a rejected resubscription, and receives the
next changed public snapshot without reconnecting. Recovery requires a later
notification, not an unbounded retry loop. This is live best-effort delivery,
not durable acknowledgement or retained event replay.

All lobby part sets use atomic bounded queue insertion behind existing critical
FIFO entries. Queue overflow closes only the slow delivery. The producer owns
no registry/room/subscriber cycle and is aborted when the registry broker drops.
`lobby_live` exercises real HTTP+WS recovery, multipart pressure, idle authority
and actor phases. The [room HTTP consumer](../../examples/room_http_consumer.rs)
demonstrates the combined HTTP and WebSocket routers with owned runtime shutdown.

## Session recovery and statistics

Successful identity mutations return a `session` response with rotated cookie and CSRF,
including logout, which returns a fresh bootstrap session. Seated source
principals cannot log out or change identity (HTTP 409). Invalid credentials,
duplicate normalized registration names, and unknown login names share the
same sanitized HTTP 401 response. There is no account-listing or arbitrary-user
statistics endpoint.

A lost mutation response does not imply rollback: the auth supervisor finishes
accepted rotation and revocation even if the HTTP requester disappears. Recover
with `GET /api/v1/session` before another mutation. If the rotated cookie was
lost, this establishes a new bootstrap; a registered account can log in again,
whereas an orphaned guest has no recovery credential.

Registered own-stat requests return exact decimal-string committed aggregates.
`biggestWin` and `biggestLoss` are the largest positive and negative per-hand net
changes, reported as magnitudes; either is zero when no such result exists.
Authenticated guests receive HTTP 403 with `error.type` equal to
`GUEST_STATS_UNAVAILABLE`, not zero saved history. Missing, bootstrap and expired
sessions receive HTTP 401 `UNAUTHORIZED`. Guest identities/results are never
persisted. Consumers derive ratios and display zero denominators as unavailable.

## Server integration

The [launcher](../app/mod.rs) retains the shared `AuthRuntime` and starts
`RoomRuntime::start_durable` with the SQLite writer. It supplies the same room
service to the HTTP mutation router and `WsState::with_rooms`. On shutdown it
stops the rooms before draining authentication, the HTTP server, and the writer.
In local mode, source-IP budgets use the loopback transport peer, supplied via
`ConnectInfo<SocketAddr>`. Server mode accepts requests through a private Unix
socket. The local HTTPS proxy overwrites `X-OpenHoldem-Client-IP` at that boundary
to supply the client address. The configured HTTPS policy uses the Secure
`__Host-openholdem` cookie. See the [Linux deployment guide](../../../deploy/linux/README.md).

## Room WebSocket commands

### Sit out

Authenticated room members may send the existing `set_sit_out` command with
`sitOut: true` to exclude themselves from future hands, or `false` to become
Ready again. Sitting in never grants chips; a zero stack remains ineligible.
This changes no current dealt participation, turn ID or deadline, cards,
commitments, pending outcome, seat lease or administrator. It is permitted during
play and pending/failed settlement, but an accepted Close intent rejects it.
A changed request publishes one metadata revision before its correlated Accepted;
an identical request is Accepted at the unchanged revision without publication.
Existing stale-revision action checks still apply after a metadata change.
Permitted sole-admin settings replacement preserves the current sit-out choice,
including choices accepted while custom preparation was running.

### Update settings

Compose `ws::handler::WsState::with_rooms(rooms.clone(), policy)` with the same
`RoomService` supplied to the HTTP mutation router. It derives authentication
and registry from that service. `WsState::new(auth, registry, policy)` remains a
raw/generic-actor transport constructor: its `update_settings` is explicitly
unsupported (`ILLEGAL_ACTION`). The native Rust entry point is
`RoomService::update_settings(actor, member, settings)`.

Production `update_settings` shares HTTP's checked settings conversion. Numeric
mode requires disabled visuals; custom mode preserves exact counts and fixed
buy-in bounds. The current sole administrator may replace settings only before
the first hand, without another seated player. These guards and current session,
membership and administrator authority are checked again by the actor after
preparation. A prepared error never overrides a newer authorization failure.

Successful nonblocking `BeginWireSettings` enqueue admits the logical command;
it is not an Accepted result. There is one in-flight wire settings slot per room
and a shared fail-fast 128-job budget. Custom preparation uses bounded,
runtime-owned native CPU threads and the existing single-worker solver/cache
pool. Actor and socket read loops do not await solver work. The actor owns one
borrowed completion receiver and publishes exactly one correlated result:
Accepted at the revision returned by atomic replacement, or Rejected at its
current serialized revision. Pre-admission failures retain ordinary typed Error
responses without inventing a room revision. An update does not subscribe its
requester to room snapshots or terminal notifications.

If Close overtakes admitted preparation on a healthy socket before the first
hand, the order is Close Accepted(N+1), the original settings command's Rejected
with `ROOM_UNAVAILABLE` at N+1, then RoomClosed(N+1). This does not wait for the
solver. Deferred close rejects settings at its actual current revision, not a
predicted later settlement/terminal revision. Queued Begin registrations are
drained before terminal publication. The worker owns only a one-shot sender;
late candidates are discarded and cannot reply, mutate a room or close a newer
socket binding.

Transport disconnect after admission does not cancel an already enqueued logical
command when its session remains valid. A reconnect reads the authoritative
outcome, not a replay queue. Revocation/expiry before final execution prevents
mutation and protected delivery. Runtime shutdown/Drop first closes admission,
cancels gates and matching pending deliveries, and aborts actors. It then joins
every owned CPU thread outside the ownership lock. Joining can block the
runtime owner during shutdown or drop. Room and global permits remain held until
the actors and workers finish. In durable mode, explicit shutdown then drains
accepted settlement requests and reports unresolved writes.
