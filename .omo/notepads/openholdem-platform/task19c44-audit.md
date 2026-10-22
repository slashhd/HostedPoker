# Task19c And Task44 Independent Gate

- Verdict: APPROVE. Confidence: High. No blocking correctness, security, concurrency or resource-growth findings.
- Reviewer: Oracle, session ses_e9f57ccc6ffewHflrIjHQtHobI, task bg_1ab6dac8; read-only review completed in10m21s. Parent persists its returned verdict because reviewer had no write authority.
- Scope: existing solver19c and registered WS idle-renewal44 drafts, including final ephemeral-port parent delta. Not approval of actual lobby19b, durable actor/database gate22, UI26 or100-player/release gates.

## Verified Findings

- Cache ownership remains eight strong references; distinct live/building residency is atomically bounded136. Canonical weak keys reuse live evicted backing, including saturation. Reservation precedes DP build; Resident table field precedes permit field in drop order.
- ChangeTable stays non-Clone. Opaque leases expose neither Arc nor a public table accessor. Both public solver service APIs share one cache and fail-fast blocking worker, retaining its permit through requester cancellation.
- NLHE construction consumes exactly one matching full-cap custom lease, including numeric mode. Rejected grants drop provisional ownership. No actor-side custom DP rebuild or per-room table clone.
- Registered lease extension occurs only after successful durable touch. Operational metadata failures do not grant replacement authority or bootstrap fallback and preserve only existing still-valid leases. Unknown, integrity, row-count and credential-transaction failures remain fatal; supervisor fail-closes Unavailable only.
- One coalesced watch and one concurrent renewal future per registered connection; parsed non-Hello commands/matching Pongs signal activity.12h idle,7d absolute,guest24h,logout/rotation/expiry controls remain enforced.

## Independent Reproduction

- Solver actor/cancellation/constructor/lease targets:11passed.
- WS idle suite:20passed; actual OS-assigned127.0.0.1:58592; completed BUSY observations5637ms/5608ms.
- Full locked backend suite independently green; parent325Rust+7doctest count consistent with actual results.
- Formatting, locked all-target Clippy with warnings denied, locked build and git diff --check pass. Product tracked diff remained15files,+307/-54 during review.
- Parent hands-on matrix and worker proof receipts audited. LSP unavailable through repeated timeouts; compiler/Clippy fallback explicitly accepted, not a clean-LSP claim.

## Non-Blocking Notes

- storage_failure.rs and custom_solver_actor.rs are near the size warning threshold; split before future growth.
- No unsafe code, credential logging, unbounded task creation, cache/history growth or scope expansion found.
- Keep task26 plan-state changes separate from functional source commits. User's MAIN-only rule overrides the review skill's generic worktree recipe.
