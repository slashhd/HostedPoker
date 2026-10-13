//! Canonical settlements preserve all participants and exclude private game data.

use openholdem_backend::engine::{
    errors::EngineError,
    ids::{HandId, PlayerId, UserId},
    money::ChipAmount,
    outcome::{PayloadHash, PendingOutcome, Settlement},
    participants::{HandStart, Participant},
};
use uuid::Uuid;

fn fixture() -> Result<(HandStart, Vec<Settlement>), EngineError> {
    let player = PlayerId::from_uuid(Uuid::from_u128(1));
    let guest = PlayerId::from_uuid(Uuid::from_u128(2));
    let amount = ChipAmount::new(100)?;
    Ok((
        HandStart::new(
            HandId::from_uuid(Uuid::from_u128(3)),
            vec![
                Participant::new(player, Some(UserId::from_uuid(Uuid::from_u128(4))), amount),
                Participant::new(guest, None, amount),
            ],
        )?,
        vec![
            Settlement::new(player, amount, ChipAmount::ZERO),
            Settlement::new(guest, amount, ChipAmount::ZERO),
        ],
    ))
}

#[test]
fn canonical_payload_is_order_independent_and_hashes_exact_bytes() -> Result<(), EngineError> {
    let (start, settlements) = fixture()?;
    let mut reordered = settlements.clone();
    reordered.reverse();
    let mut participants = start.participants().to_vec();
    participants.reverse();
    let reordered_start = HandStart::new(start.hand_id(), participants)?;
    let hashed_bytes = std::cell::RefCell::new(Vec::new());
    let hasher = |bytes: &[u8]| {
        assert!(bytes.starts_with(b"openholdem.outcome.v1\0"));
        hashed_bytes.replace(bytes.to_vec());
        PayloadHash::from_bytes([42; 32])
    };

    let first = PendingOutcome::new(start, settlements, &hasher)?;
    let second = PendingOutcome::new(reordered_start, reordered, &hasher)?;

    assert_eq!(first.canonical_payload(), second.canonical_payload());
    assert_eq!(first.canonical_payload(), hashed_bytes.borrow().as_slice());
    assert_eq!(first, second);
    assert_eq!(
        first.identity().payload_hash(),
        PayloadHash::from_bytes([42; 32])
    );
    Ok(())
}

#[test]
fn missing_duplicate_and_foreign_results_are_rejected() -> Result<(), EngineError> {
    let (start, settlements) = fixture()?;
    let hasher = |_: &[u8]| PayloadHash::from_bytes([0; 32]);
    let first = settlements
        .first()
        .copied()
        .ok_or(EngineError::EmptyParticipants)?;
    let foreign = Settlement::new(
        PlayerId::from_uuid(Uuid::from_u128(99)),
        ChipAmount::new(100)?,
        ChipAmount::ZERO,
    );

    let results = [vec![first], vec![first, first], vec![first, foreign]]
        .map(|results| PendingOutcome::new(start.clone(), results, &hasher));

    assert!(results.iter().all(Result::is_err));
    Ok(())
}

#[test]
fn unbalanced_outcome_is_rejected() -> Result<(), EngineError> {
    let (start, mut settlements) = fixture()?;
    settlements.pop();
    settlements.push(Settlement::new(
        PlayerId::from_uuid(Uuid::from_u128(2)),
        ChipAmount::new(101)?,
        ChipAmount::new(1)?,
    ));

    let result = PendingOutcome::new(start, settlements, &|_: &[u8]| {
        PayloadHash::from_bytes([0; 32])
    });

    assert_eq!(result, Err(EngineError::ValueNotConserved));
    Ok(())
}

#[test]
fn refund_does_not_count_as_win_and_showdown_win_requires_award() -> Result<(), EngineError> {
    let (start, _) = fixture()?;
    let first = PlayerId::from_uuid(Uuid::from_u128(1));
    let second = PlayerId::from_uuid(Uuid::from_u128(2));
    let settlements = vec![
        Settlement::new(first, ChipAmount::new(80)?, ChipAmount::ZERO)
            .with_refund(ChipAmount::new(20)?),
        Settlement::new(second, ChipAmount::new(120)?, ChipAmount::new(40)?).at_showdown(),
    ];

    let outcome = PendingOutcome::new(start, settlements, &|_: &[u8]| {
        PayloadHash::from_bytes([0; 32])
    })?;

    let refund = outcome
        .results()
        .first()
        .ok_or(EngineError::EmptyParticipants)?;
    let winner = outcome
        .results()
        .last()
        .ok_or(EngineError::EmptyParticipants)?;
    assert!(!refund.won());
    assert!(!refund.showdown_won());
    assert!(winner.won());
    assert!(winner.showdown_played());
    assert!(winner.showdown_won());
    Ok(())
}

#[test]
fn canonical_payload_changes_with_frozen_identity_and_start_stack() -> Result<(), EngineError> {
    let (start, _) = fixture()?;
    let first = start
        .participants()
        .first()
        .ok_or(EngineError::EmptyParticipants)?;
    let last = start
        .participants()
        .last()
        .ok_or(EngineError::EmptyParticipants)?;
    let changed = HandStart::new(
        start.hand_id(),
        vec![
            Participant::new(first.player_id(), None, ChipAmount::new(90)?),
            Participant::new(last.player_id(), None, ChipAmount::new(110)?),
        ],
    )?;
    let settlements = vec![
        Settlement::new(
            first.player_id(),
            ChipAmount::new(100)?,
            ChipAmount::new(10)?,
        ),
        Settlement::new(last.player_id(), ChipAmount::new(100)?, ChipAmount::ZERO),
    ];
    let hasher = |_: &[u8]| PayloadHash::from_bytes([0; 32]);

    let original = PendingOutcome::new(start, settlements.clone(), &hasher)?;
    let altered = PendingOutcome::new(changed, settlements, &hasher)?;

    assert_ne!(original.canonical_payload(), altered.canonical_payload());
    Ok(())
}

#[test]
fn credits_exceeding_end_stack_are_rejected() -> Result<(), EngineError> {
    let (start, _) = fixture()?;
    let results = vec![
        Settlement::new(
            PlayerId::from_uuid(Uuid::from_u128(1)),
            ChipAmount::new(100)?,
            ChipAmount::new(90)?,
        )
        .with_refund(ChipAmount::new(11)?),
        Settlement::new(
            PlayerId::from_uuid(Uuid::from_u128(2)),
            ChipAmount::new(100)?,
            ChipAmount::ZERO,
        ),
    ];

    let result = PendingOutcome::new(start, results, &|_: &[u8]| PayloadHash::from_bytes([0; 32]));

    assert_eq!(result, Err(EngineError::InvalidCredits));
    Ok(())
}

#[test]
fn chip_gain_without_award_is_rejected_before_hashing() -> Result<(), EngineError> {
    for refund in [ChipAmount::ZERO, ChipAmount::new(20)?] {
        let (start, _) = fixture()?;
        let results = vec![
            Settlement::new(
                PlayerId::from_uuid(Uuid::from_u128(1)),
                ChipAmount::new(120)?,
                ChipAmount::ZERO,
            )
            .with_refund(refund),
            Settlement::new(
                PlayerId::from_uuid(Uuid::from_u128(2)),
                ChipAmount::new(80)?,
                ChipAmount::ZERO,
            ),
        ];
        let hashed = std::cell::Cell::new(false);

        let result = PendingOutcome::new(start, results, &|_| {
            hashed.set(true);
            PayloadHash::from_bytes([0; 32])
        });

        assert_eq!(result, Err(EngineError::InvalidCredits));
        assert!(!hashed.get());
    }
    Ok(())
}
