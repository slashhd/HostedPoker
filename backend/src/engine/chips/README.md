# Custom Solver Ownership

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

## Live Factory Handoff (Task19b)

Prepare the optional custom lease before entering `RoomActor::attach` or any
registry/actor lock, then move it into the factory closure:

```rust,ignore
let lease = match custom_denominations {
    Some(values) => Some(prepare_custom_solver(values).await?),
    None => None,
};
RoomActor::attach(owner, move |settings, grants| {
    NlheGame::new(settings, grants, lease)
}, clock)?;
```

`NlheGame::new` accepts exactly one matching custom lease at the global cap,
including numeric custom rooms, or `None` for automatic rooms. Automatic tables
remain cheap independently owned greedy tables. Do not pin a custom lease on
`Admission`, immutable registry room data, or another owner that survives actor
closure. Failed construction/cancellation must drop the candidate. Existing
registry warming remains borrowing-only and does not supply actor ownership;
Task19b must wire the new preparation into its live factory/publication path.

The custom actor test uses the real room actor and a trusted fixture receipt.
That proves synchronous payment/settlement ownership, not real database durable
settlement gate22.
