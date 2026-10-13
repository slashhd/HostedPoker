//! Frozen identity and stack boundaries.

use openholdem_backend::engine::{
    errors::EngineError,
    ids::{HandId, PlayerId, UserId},
    money::ChipAmount,
    participants::{HandStart, Participant},
};
use uuid::Uuid;

#[test]
fn duplicate_principals_and_users_are_rejected() {
    let player = PlayerId::from_uuid(Uuid::from_u128(1));
    let user = UserId::from_uuid(Uuid::from_u128(2));
    let participant = Participant::new(player, Some(user), ChipAmount::MAX);
    let alias = Participant::new(
        PlayerId::from_uuid(Uuid::from_u128(3)),
        Some(user),
        ChipAmount::ZERO,
    );
    let hand = HandId::from_uuid(Uuid::from_u128(4));

    let duplicate_player = HandStart::new(hand, vec![participant, participant]);
    let duplicate_user = HandStart::new(hand, vec![participant, alias]);

    assert_eq!(duplicate_player, Err(EngineError::DuplicatePlayer(player)));
    assert_eq!(duplicate_user, Err(EngineError::DuplicateUser(user)));
}

#[test]
fn empty_snapshot_is_rejected() {
    let hand = HandId::from_uuid(Uuid::from_u128(1));

    let result = HandStart::new(hand, vec![]);

    assert_eq!(result, Err(EngineError::EmptyParticipants));
}

#[test]
fn snapshot_keeps_authorized_facts_after_membership_changes() -> Result<(), EngineError> {
    let player = PlayerId::from_uuid(Uuid::from_u128(1));
    let user = UserId::from_uuid(Uuid::from_u128(2));
    let amount = ChipAmount::new(100)?;
    let mut membership = vec![Participant::new(player, Some(user), amount)];
    let frozen = HandStart::new(HandId::from_uuid(Uuid::from_u128(3)), membership.clone())?;

    membership.clear();

    assert_eq!(
        frozen.participants(),
        &[Participant::new(player, Some(user), amount)]
    );
    Ok(())
}
