use crate::{rooms::TestResult, support::Poker};
use openholdem_backend::{
    engine::{
        nlhe::view::{PlayerView, ViewPhase},
        outcome::{PayloadHash, PendingOutcome},
    },
    protocol::dto::views::Phase,
    ws::commands::Snapshot,
};

pub fn identical(actual: &PendingOutcome, saved: &PendingOutcome) {
    assert!(actual == saved, "retry changed full frozen outcome");
    assert!(
        actual.canonical_payload() == saved.canonical_payload(),
        "retry changed canonical bytes"
    );
    assert!(
        actual.identity() == saved.identity(),
        "retry changed identity"
    );
    assert!(
        actual.identity().hand_id() == saved.identity().hand_id(),
        "retry changed hand"
    );
    assert!(
        actual.identity().payload_hash() == saved.identity().payload_hash(),
        "retry changed digest"
    );
    assert!(
        actual.start() == saved.start(),
        "retry changed frozen start"
    );
    assert!(
        actual.start().participants() == saved.start().participants(),
        "retry changed participants"
    );
    assert!(
        actual.results() == saved.results(),
        "retry changed settlement results"
    );
    assert!(
        PayloadHash::sha256(actual.canonical_payload()) == saved.identity().payload_hash(),
        "canonical digest mismatch"
    );
}

pub fn pending(actual: &Snapshot<PlayerView>, saved: &Snapshot<PlayerView>) {
    assert!(actual.settling, "uncommitted outcome lost settling flag");
    assert!(actual.turn.is_none(), "uncommitted outcome exposed turn");
    assert_eq!(actual.view.phase, ViewPhase::Settling);
    assert!(actual.room == saved.room, "room incarnation changed");
    assert!(
        actual.view == saved.view,
        "pending projection changed before exact success"
    );
}

pub fn frozen(poker: &Poker, before: &PlayerView, saved: &PendingOutcome) -> TestResult {
    let [owner, guest] = &poker.members;
    let owner = saved.start().participant(owner.seat()?.player_id)?;
    let guest = saved.start().participant(guest.seat()?.player_id)?;
    assert!(
        owner.user_id().is_some(),
        "registered creator lost frozen user mapping"
    );
    assert!(
        guest.user_id().is_none(),
        "guest acquired registered user mapping"
    );
    assert_eq!(saved.start().participants().len(), 2);
    assert!(
        before.hand_id != Some(saved.identity().hand_id()),
        "hand identity reused"
    );
    for participant in saved.start().participants() {
        let seat = before
            .seats
            .iter()
            .find(|seat| seat.player_id == participant.player_id())
            .ok_or(openholdem_backend::ws::commands::ActorError::Invariant)?;
        assert!(
            participant.starting_stack() == seat.stack,
            "start stack reconstructed from pending balance"
        );
    }
    Ok(())
}

pub fn committed(snapshot: &Snapshot<PlayerView>, saved: &PendingOutcome) -> TestResult {
    assert!(!snapshot.settling, "exact success did not clear pending");
    assert!(
        snapshot.turn.is_none(),
        "commit unexpectedly started another hand"
    );
    assert!(
        snapshot.view.hand_id == Some(saved.identity().hand_id()),
        "commit changed current hand"
    );
    let result = snapshot
        .view
        .last_result
        .as_ref()
        .ok_or(openholdem_backend::ws::commands::ActorError::Invariant)?;
    assert!(
        result.hand_id == saved.identity().hand_id(),
        "wrong hand result committed"
    );
    assert_eq!(result.players.len(), saved.results().len());
    for settlement in saved.results() {
        let player = result
            .players
            .iter()
            .find(|player| player.player_id == settlement.player_id())
            .ok_or(openholdem_backend::ws::commands::ActorError::Invariant)?;
        assert!(
            player.end_stack == settlement.end_stack(),
            "wrong committed stack"
        );
        assert!(player.award == settlement.award(), "wrong committed award");
        assert!(
            player.unmatched_refund == settlement.refund(),
            "wrong committed refund"
        );
        let seat = snapshot
            .view
            .seats
            .iter()
            .find(|seat| seat.player_id == settlement.player_id())
            .ok_or(openholdem_backend::ws::commands::ActorError::Invariant)?;
        assert!(
            seat.stack == settlement.end_stack(),
            "award missing from committed seat"
        );
    }
    assert!(matches!(
        snapshot.phase,
        Phase::Paused {} | Phase::ResultDisplay {}
    ));
    Ok(())
}
