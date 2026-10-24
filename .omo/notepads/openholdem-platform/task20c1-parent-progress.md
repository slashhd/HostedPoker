# Task20c1 Parent Review In Progress

Native departure writer bg_5d809b7e completed21Rustpaths+evidence without staging/commit,basee235a31. Parent read ALL21Rustpaths and auth/leases.rs plus worker evidence. Source remains an unapproved/uncommitted candidate; worker422backend/239frontend claims are not yet parent final-source gates.

## Actual Parent Baseline

- `rtk cargo test --locked --manifest-path backend/Cargo.toml --test room_departure --lib`:70passed/2suites/6.78s,exit0,unfilteredalllibrary+7departurecases.
- `rtk cargo fmt --manifest-path backend/Cargo.toml --all -- --check`:exit0.
- No parent source edits yet. Existing current21path scope preserved.

## Race Hypothesis To Prove Before Acceptance

`actor_departure.rs:135` first checks Delivery.is_open, then calls `wire_snapshot(&sink.session)?`. `SessionLease::is_valid` reads its Clock each time. If one peer expires/revokes between the first check and snapshot authorization, expected ActorError::Forbidden may propagate through the post-release helper to dispatch/run and stop the ENTIRE room. Genuine trusted projection/invariant errors are intentionally actor-fatal, but ordinary recipient authorization expiry must remain isolated as required by existing authenticated/slow-client transport contracts.

This is a SOURCE-GROUNDED HYPOTHESIS, not a reproduced network exploit or confirmed blocker yet. Bounded debugger bg_73512806 / ses_e9045f958ffe2SEXZq5252HoY1 owns only actor_departure.rs plus a small deterministic auth-expiry regression module/helper. It must reproduce real Clock/session expiry between checks with one canonical auth/DB context, clean up before RED assertions, and fix only if confirmed. Expected narrow fix would close only Forbidden recipient; Invariant/Engine failures still propagate. Existing fatal-projection unit must remain unchanged/passing. No auth production, engine, otherWIP, wire or manifest changes.

Parent final fullsuite,manualnativeWSconsumer,diagnostics,independentgate andatomiclanding follow actual completion. No other writer/Cargo owner is active. Native at-rest boundary remains separate from wireleave/full21; no parent20completion.

Subsequent result: hypothesisCONFIRMEDbytwoactualREDs,thenfixedonlyForbiddenrecipientclassification. GenuineInvariant/Engineerrorsstillpropagate;originalfatalunitunchanged. Parentreadbothchangedfilesandfinalsource,ran423backend/239frontend/fullgates/manualnativeWSconsumerwithcleanup;allpass,all22LSPrequests timeout. Finalmatrix task20c1-parent-gate.md supersedes this progress state. Independentgatepending,noapprovalyet.
