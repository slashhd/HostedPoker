# Task20c0 Engine Release Prerequisite

Goal: one generic synchronous between-hand RoomGame::release(player)->SeatBalance operation, with an exact non-mutating rejection contract and retained NLHE state. Base6b4aa9f,MAIN. This is the minimum engine prerequisite explicitly pulled forward for the actor-native at-rest departure/succession kernel recommended in task20c-ownership-boundary.md. It is NOT actor membership, wireleave or fullTask21 completion.

## Before Coding Scenarios

1. Happy pre-hand release returns exact current stack/inventory and removes only that ready seat from subsequent hand eligibility; other seats/configuration unchanged. Numeric and physical balances remain exact.
2. Unknown player and any playing/settling hand reject without changing projected view,turn,pending outcome identity/hash or participant set. Removing an undealt reservation while another hand plays is also rejected by this narrowly between-hand contract.
3. After exact trusted fixture commit, release retains immutable last_result and previous button/blind anchors. Next hand excludes departed seat and advances from prior anchors, not a reconstructed game. No real DB durability claim from fixture commit.
4. The non-NLHE fake implements the same release contract; no poker logic enters the generic RoomGame interface. Custom/numeric solver ownership remains with the existing game, with no new DP construction/copy/service path.

Tests belong in backend/tests/room_release.rs and existing support homes where useful; read current actor/hand lifecycle/masking cases before changes. Expected direct proof: `rtk cargo test --locked --manifest-path backend/Cargo.toml --test room_release` executes nonzero meaningful cases. Real library surface: `rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_release_consumer`, with owned game/fixture resources released and explicit proof output.

## Source Grounding

- RoomGame currently has admit/balance but no release; actual repository query found ONLY NlheGame and tests/support/actor_fake.rs implement it.
- NlheState::set_seat at state.rs:130 validates candidate roster atomically, rejects unresolved dealt participants and leaves previous/last_result unchanged. Explicit release phase guard must additionally reject undealt reservation removal during play.
- NlheGame currently owns state/solvers/custom lease; preserve that object and its previous/last_result, never reconstruct it for removal.
- Generic engine release may allow empty roster; the later actor-native boundary rejects WouldOrphanRoom. No nullable admin snapshots or new empty-room timer in this prerequisite.

Full backend/fmt/all-targetClippy/lockedbuild and actual library consumer follow implementation; diagnostics on every changed Rust path with known timeout limitation. No actor/drop/delivery/admin/wire/settings service/DB/UI changes or commits by executor. Stop its run at this primitive plus proof; actor chronology/departure comes after parent verification and atomic landing.
