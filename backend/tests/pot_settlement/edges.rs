use super::*;
use openholdem_backend::engine::{
    nlhe::{
        betting::{ActionRequest, BettingError},
        evaluator::{evaluate_five, evaluate_seven},
        seating::{Availability, SeatedPlayer},
        state::StartError,
    },
    participants::Participant,
};
use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;

#[test]
fn board_tie_excludes_folded_money_from_eligibility_but_not_pots() -> TestResult {
    let mut table = table(&[1, 101, 203, 307, 401])?;
    start(&mut table, 33)?;
    act(&mut table, 1, Action::Fold)?;
    act(&mut table, 2, Action::Check)?;
    act(&mut table, 3, Action::AllIn)?;
    act(&mut table, 4, Action::AllIn)?;
    act(&mut table, 0, Action::Call)?;

    act(&mut table, 2, Action::Call)?;

    let pending = table.pending_outcome().ok_or("pending")?;
    assert_eq!(
        pending
            .pots()
            .iter()
            .map(|pot| pot.amount().value())
            .collect::<Vec<_>>(),
        [5, 606, 208]
    );
    for pot in pending.pots() {
        assert!(!pot.eligible().contains(&principal(1)));
    }
    for (index, award, refund, end) in [
        (0, 1, 0, 1),
        (1, 0, 0, 100),
        (2, 204, 0, 204),
        (3, 307, 0, 307),
        (4, 307, 94, 401),
    ] {
        let result = pending
            .settlement()
            .results()
            .iter()
            .find(|result| result.player_id() == principal(index))
            .ok_or("result")?;
        assert_eq!(
            (result.award(), result.refund(), result.end_stack()),
            (amount(award), amount(refund), amount(end))
        );
        assert_eq!(result.showdown_played(), index != 1);
    }
    let hand = table.hand().ok_or("hand")?;
    let board = <[_; 5]>::try_from(hand.deal().board())?;
    let expected = evaluate_five(&board)?;
    for player in hand.players() {
        let [first, second] = *hand.deal().hole_cards(player.seat()).ok_or("holes")?;
        let [one, two, three, four, five] = board;
        assert_eq!(
            evaluate_seven(&[first, second, one, two, three, four, five])?,
            expected
        );
    }
    Ok(())
}

#[test]
fn commit_preserves_reservations_next_hand_flags_and_frozen_zero_net_departures() -> TestResult {
    let mut table = table(&[100, 100, 100])?;
    start(&mut table, 31)?;
    let snapshot = table.hand().ok_or("hand")?.snapshot().clone();
    act(&mut table, 1, Action::Fold)?;
    act(&mut table, 2, Action::Check)?;
    table.set_availability(seat(0), Availability::SittingOut)?;
    table.set_seat(
        seat(5),
        Some(SeatedPlayer::new(
            Participant::new(principal(5), None, amount(123)),
            None,
            Availability::Waiting,
        )?),
    )?;
    act(&mut table, 0, Action::Fold)?;
    let frozen = table.pending_outcome().ok_or("pending")?.clone();
    let reserved = table.seats().get(5).ok_or("reserved")?.clone();

    table.commit_outcome(frozen.settlement().identity())?;

    assert_eq!(
        table
            .committed_outcome()
            .ok_or("committed")?
            .settlement()
            .start(),
        &snapshot
    );
    let zero = frozen
        .settlement()
        .results()
        .iter()
        .find(|result| result.player_id() == principal(0))
        .ok_or("folder")?;
    assert_eq!(
        zero.end_stack(),
        snapshot.participant(principal(0))?.starting_stack()
    );
    assert_eq!(table.seats().get(5), Some(&reserved));
    assert!(
        !table
            .seats()
            .first()
            .and_then(Option::as_ref)
            .ok_or("seat")?
            .eligible()
    );
    assert_eq!(
        table.start_hand(HandPreparation::new(hand_id(1), &[])),
        Err(StartError::Participants(EngineError::HandIdReused))
    );
    table.set_seat(seat(0), None)?;
    table.start_hand_with_entropy(
        HandPreparation::new(hand_id(2), &[]),
        &mut ChaCha20Rng::seed_from_u64(99),
    )?;
    let hand = table.hand().ok_or("next")?;
    assert_eq!(hand.positions().big_blind(), seat(1));
    assert_eq!(hand.positions().button(), seat(2));
    assert_eq!(
        hand.snapshot().participant(principal(1))?.starting_stack(),
        amount(99)
    );
    assert_eq!(
        hand.snapshot().participant(principal(2))?.starting_stack(),
        amount(101)
    );
    assert_eq!(hand.players().len(), 2);
    assert_eq!(frozen.settlement().start(), &snapshot);
    Ok(())
}

#[test]
fn stale_and_foreign_receipts_preserve_playing_pending_and_committed_phases() -> TestResult {
    let mut table = table(&[100, 100])?;
    let fake = OutcomeIdentity::new(hand_id(1), PayloadHash::from_bytes([0; 32]));
    assert_eq!(
        table.commit_outcome(fake),
        Err(EngineError::OutcomeNotPending)
    );
    start(&mut table, 31)?;
    act(&mut table, 0, Action::Fold)?;
    let prior = table
        .pending_outcome()
        .ok_or("pending")?
        .settlement()
        .identity();
    table.commit_outcome(prior)?;
    table.start_hand_with_entropy(
        HandPreparation::new(hand_id(2), &[]),
        &mut ChaCha20Rng::seed_from_u64(99),
    )?;
    let players = table.hand().ok_or("hand")?.players().to_vec();
    assert_eq!(
        table.commit_outcome(prior),
        Err(EngineError::OutcomeNotPending)
    );
    assert_eq!(table.hand().ok_or("hand")?.players(), players);
    act(&mut table, 1, Action::Fold)?;
    let pending = table.pending_outcome().ok_or("pending")?.clone();
    let identity = pending.settlement().identity();

    let rejected = table.commit_outcome(OutcomeIdentity::new(
        prior.hand_id(),
        identity.payload_hash(),
    ));

    assert_eq!(rejected, Err(EngineError::OutcomeIdentityMismatch));
    assert_eq!(table.pending_outcome(), Some(&pending));
    assert_eq!(
        table.apply_action(principal(0), ActionRequest::new(Action::AllIn)),
        Err(BettingError::BettingComplete)
    );
    assert_eq!(table.pending_outcome(), Some(&pending));
    table.commit_outcome(identity)?;
    let final_seats = table.seats().to_vec();
    assert_eq!(
        table.commit_outcome(prior),
        Err(EngineError::OutcomeNotPending)
    );
    assert_eq!(table.committed_outcome(), Some(&pending));
    assert_eq!(table.seats(), final_seats);
    Ok(())
}
