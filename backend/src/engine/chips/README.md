# Custom chip solver ownership

Custom chip denominations use a bounded change table to find exact payments
and refunds. The service builds these tables off the async runtime and shares
them with room actors through leases.

`ChangeTable` is immutable and deliberately does not implement `Clone`. Trusted
standalone mathematical callers can still construct a table directly. The
service's bounds account only for its own pool, not arbitrary trusted callers or
process RSS.

`SolverCache` owns at most eight strong cache references. FIFO eviction removes
one before a missing table is built. `CustomSolverLease` shares an immutable
resident without copying DP backing; its fields, Arc, and table extraction are
hidden. Only crate-internal engine adapters can borrow its table.

Each pool has one fixed cap and canonical sorted-denomination keys. A weak index
reuses evicted residents that actors still hold. Dead keys are pruned before
building and again after residency reservation, including concurrent lease drops.
The index never exceeds the residency limit. There is no per-action worker call
or actor-side custom build.

The production service pool allows 136 distinct live/building residents: 128
room slots plus eight cache/preparation headroom slots. Reservation precedes the
builder. A resident declares the table before its permit, so Rust drops DP backing
before releasing the slot. Lease destruction only uses Arc and a std atomic
counter, never a pool lock or an async runtime. At cap 1,000,000 the DP backing
bound is 136 * 4,000,004 = 544,000,544 bytes, excluding metadata/allocator overhead.
Nine and 128 distinct active profiles are legal; this is not an eight-room limit.

`chip_service::prepare_custom_solver(denominations).await` and
`with_custom_solver(denominations, operation).await` use the same process-wide
pool and existing single fail-fast blocking-worker permit. Both worker and
residency saturation return `ChipServiceError::Busy`. Cancellation retains the
worker permit inside the queued/running blocking job. Build failures release
residency; an unreceived lease result drops normally, leaving only bounded cache
ownership.

## Room lifecycle

`RoomRegistry::create_prepared` prepares the optional lease before publishing
the room. `RoomService::create` moves the lease into the `RoomActor::attach`
factory, where `NlheGame::new` takes ownership. See [room creation](../../ws/creation.rs)
and [runtime composition](../../ws/runtime.rs).

`NlheGame::new` accepts one matching custom lease at the global cap, including
for custom rooms with chip visuals disabled. Automatic rooms pass `None` and
build their own greedy change tables. Keep custom leases with the actor so that
closing a room releases its lease. Failed construction and cancelled creation
also release the candidate lease.

The [custom solver actor test](../../../tests/custom_solver_actor.rs) uses a real
room actor and a fixture receipt to check synchronous payment and settlement.
The [durable runtime tests](../../../tests/durable_runtime.rs) cover SQLite
settlement and shutdown.
