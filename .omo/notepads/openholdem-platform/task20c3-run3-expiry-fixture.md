# Task 20C3 Run 3 Expiry Fixture Cleanup

Status: UNVERIFIED (source-only edit and readback; no runtime GREEN claim).

## Exact Delta

- Changed only `expired_admin_is_denied_before_failed_retry_and_live_admin_can_retry` in `backend/src/ws/actor_settlement_edges_tests.rs`.
- Removed the early `members.get_mut(&player).ok_or("member")?` and `member.admin = true` statements.
- After every expiry-denial assertion, immediately before the healthy session's Resume, added an iteration over actual actor members assigning `member.admin = *id == player`, followed by `fixture.actor.publish()?`.
- Source delta: two removed lines, four added lines, net +2 lines. Readback shows 256 physical lines; excluding eight blank lines gives 248 nonblank lines including attributes, within the 250-line ceiling but in the warning band. Split before a future addition would exceed the ceiling; no compression, helper, or suppression was added here.

## Reason And Contract Review

- The former setup promoted the healthy member while leaving the original admin promoted, creating an invalid two-admin fixture.
- `administer` calls `authorize_admin` before retrying a failed settlement. `authorize_admin` first calls `authorize`, which rejects an invalid session or mismatched membership before checking the member's admin flag. `SessionLease::is_valid` requires the current time to precede expiry.
- The original member therefore remains sole admin through clock advancement, expired Resume Forbidden, failed-state/revision retention, frozen outcome retention, healthy-view/turn comparisons, settling, and queue assertions. Denial is not confounded by demoting the expired member first.
- Only after those assertions does the private controlled fixture switch roles exclusively to the healthy member. Existing `publish()` copies actor member roles into owner seat views, keeping those fixture representations coherent before the accepted retry.
- All existing assertions, clock values (10, 11, 86_410), capability flow, and numeric attempt policy remain unchanged. The new member is still admitted after the pending outcome was frozen; the existing frozen-request assertion still checks retry identity against the frozen pending outcome rather than current membership. Frozen helpers and FakeOutcomeFrozen are unchanged.

## Source Review And Handoff

- Read the full target file, authorization/lease policy, member admission/publication code, and existing frozen settlement helpers; read back the entire changed function after patching.
- The file retains its settlement-edge-test responsibility. The edit introduces no boundary parsing, enum discrimination, escape hatch, defensive layer, helper, parameters, negative-form name, logging, production API, or authorization change.
- No other source function or file was edited. No core, native, wire, actor_tests, storage, receipt, durability, or C3 approval change; no commit.
- No shell command, Cargo invocation, formatter, LSP operation, Git operation, build, lint, or test was run in this edit-only lane. Compiler, lints, tests, and runtime behavior for this delta remain UNVERIFIED.
- Native worker bg6d382a9c retains Cargo ownership. After that owner releases it, the parent must rerun the exact expiry case and library suite before claiming this delta verified.
- Prior private 93-library/33-actor proof and its 07EA... hash predate this fixture adjustment and are not evidence for this delta. No replacement hash was computed or invented; supersede that evidence only after an actual rerun.
