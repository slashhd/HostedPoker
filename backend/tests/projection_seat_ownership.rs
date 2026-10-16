//! Current roster ownership after commit, through public projection and strict DTOs.

use openholdem_backend::{
    engine::{
        chips::{BuyInBounds, ChipConfig, CirculatingCap, Denominations, Inventory},
        ids::{HandId, PlayerId},
        money::ChipAmount,
        nlhe::{
            betting::{Action, ActionRequest},
            seating::{Availability, SeatIndex, SeatedPlayer},
            state::{HandPreparation, NlheState},
        },
        outcome::GameOutcome,
        participants::Participant,
        types::SeatCount,
    },
    protocol::{
        dto::views::SeatView,
        nlhe::{SeatMetadata, encode_view},
    },
};
use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;
use serde_json::{Value, json};
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn amount(value: u64) -> ChipAmount {
    ChipAmount::new(value).unwrap_or_else(|error| unreachable!("fixture: {error}"))
}

fn started_table() -> Result<NlheState, Box<dyn std::error::Error>> {
    let config = ChipConfig::automatic(
        BuyInBounds {
            small_blind: amount(1),
            big_blind: amount(2),
            minimum: amount(2),
            starting: amount(100),
            maximum: amount(1000),
        },
        CirculatingCap::new(10000)?,
    )?;
    let mut table = NlheState::new(SeatCount::new(10)?, config, None);
    for index in 0..2 {
        table.set_seat(
            SeatIndex::new(index)?,
            Some(SeatedPlayer::new(
                Participant::new(
                    PlayerId::from_uuid(Uuid::from_u128(100 + u128::try_from(index)?)),
                    None,
                    amount(100),
                ),
                None,
                Availability::Ready,
            )?),
        )?;
    }
    table.start_hand_with_entropy(
        HandPreparation::new(HandId::from_uuid(Uuid::from_u128(1)), &[]),
        &mut ChaCha20Rng::seed_from_u64(1212),
    )?;
    Ok(table)
}

fn pending_table() -> Result<NlheState, Box<dyn std::error::Error>> {
    let mut table = started_table()?;
    for (index, action) in [(0, Action::AllIn), (1, Action::Call)] {
        let principal = table
            .seats()
            .get(index)
            .and_then(Option::as_ref)
            .ok_or("seat")?
            .participant()
            .player_id();
        table.apply_action(principal, ActionRequest::new(action))?;
    }
    Ok(table)
}

fn committed_table() -> Result<(NlheState, SeatIndex, PlayerId), Box<dyn std::error::Error>> {
    let mut table = pending_table()?;
    let identity = table
        .pending_outcome()
        .ok_or("pending")?
        .settlement()
        .identity();
    table.commit_outcome(identity)?;
    let loser = table
        .hand()
        .ok_or("hand")?
        .players()
        .iter()
        .find(|player| player.stack() == ChipAmount::ZERO)
        .ok_or("zero-stack loser")?;
    let seat = loser.seat();
    let principal = loser.participant().player_id();
    Ok((table, seat, principal))
}

fn serialized(table: &NlheState) -> Result<Value, Box<dyn std::error::Error>> {
    let metadata: Vec<_> = table
        .seats()
        .iter()
        .flatten()
        .map(|player| SeatMetadata {
            player_id: player.participant().player_id(),
            display_name: "Public fixture".into(),
            guest: true,
            connected: true,
        })
        .collect();
    let view = encode_view(
        table.project_for(PlayerId::from_uuid(Uuid::nil()))?,
        &metadata,
    )?;
    let seats = serde_json::to_value(&view.seats)?;
    let roundtrip = serde_json::from_value::<Vec<SeatView>>(seats.clone())?;
    assert_eq!(roundtrip, view.seats);
    Ok(json!({"seats": seats, "lastResult": view.last_result}))
}

fn grant(principal: PlayerId) -> Result<SeatedPlayer, Box<dyn std::error::Error>> {
    Ok(SeatedPlayer::new(
        Participant::new(principal, None, amount(75)),
        Some(Inventory::new(
            &Denominations::new(&[1, 5])?,
            &[5, 14],
            CirculatingCap::new(10000)?,
        )?),
        Availability::Waiting,
    )?)
}

fn assert_grant(value: &Value, destination: SeatIndex) -> TestResult {
    let seat = value
        .get("seats")
        .and_then(Value::as_array)
        .ok_or("seats")?
        .iter()
        .find(|seat| seat.get("seatIndex") == Some(&json!(destination.value())))
        .ok_or("destination")?;
    assert_eq!(seat.get("stack"), Some(&json!("75")));
    assert_eq!(seat.get("status"), Some(&json!({"type":"waiting"})));
    assert_eq!(seat.get("streetCommitment"), Some(&json!("0")));
    assert_eq!(seat.get("handCommitment"), Some(&json!("0")));
    assert_eq!(
        seat.get("inventory"),
        Some(&json!([
            {"denomination":"1", "count":5}, {"denomination":"5", "count":14}
        ]))
    );
    Ok(())
}

#[test]
fn current_seat_owns_rebuy_when_completed_hand_is_committed() -> TestResult {
    let (mut table, seat, principal) = committed_table()?;
    let frozen = serialized(&table)?
        .get("lastResult")
        .cloned()
        .ok_or("result")?;
    table.set_seat(seat, Some(grant(principal)?))?;

    let projected = serialized(&table)?;

    assert_grant(&projected, seat)?;
    assert_eq!(projected.get("lastResult"), Some(&frozen));
    Ok(())
}

#[test]
fn current_seat_owns_new_grant_when_same_principal_rejoins_elsewhere() -> TestResult {
    let (mut table, original, principal) = committed_table()?;
    let frozen = serialized(&table)?
        .get("lastResult")
        .cloned()
        .ok_or("result")?;
    let destination = SeatIndex::new(7)?;
    table.set_seat(original, None)?;
    table.set_seat(destination, Some(grant(principal)?))?;

    let projected = serialized(&table)?;

    assert_grant(&projected, destination)?;
    assert_eq!(projected.get("lastResult"), Some(&frozen));
    assert_eq!(
        projected
            .get("seats")
            .and_then(Value::as_array)
            .ok_or("seats")?
            .len(),
        2
    );
    Ok(())
}

#[test]
fn current_availability_is_projected_when_completed_hand_is_committed() -> TestResult {
    let (mut table, seat, _) = committed_table()?;
    table.set_availability(seat, Availability::SittingOut)?;

    let projected = serialized(&table)?;

    let seat = projected
        .get("seats")
        .and_then(Value::as_array)
        .ok_or("seats")?
        .iter()
        .find(|value| value.get("seatIndex") == Some(&json!(seat.value())))
        .ok_or("seat")?;
    assert_eq!(seat.get("status"), Some(&json!({"type":"sitting_out"})));
    Ok(())
}

#[test]
fn hand_balances_remain_authoritative_when_awards_are_pending() -> TestResult {
    let mut table = pending_table()?;
    table.set_availability(SeatIndex::new(0)?, Availability::SittingOut)?;

    let projected = serialized(&table)?;

    for seat in projected
        .get("seats")
        .and_then(Value::as_array)
        .ok_or("seats")?
    {
        assert_eq!(seat.get("stack"), Some(&json!("0")));
        assert_eq!(seat.get("handCommitment"), Some(&json!("100")));
        assert_eq!(seat.get("status"), Some(&json!({"type":"all_in"})));
    }
    assert_eq!(projected.get("lastResult"), Some(&Value::Null));
    Ok(())
}

#[test]
fn hand_balances_remain_authoritative_when_betting_is_live() -> TestResult {
    let mut table = started_table()?;
    table.set_availability(SeatIndex::new(0)?, Availability::SittingOut)?;

    let projected = serialized(&table)?;

    for (index, remaining, held) in [(0, "99", "1"), (1, "98", "2")] {
        let seat = projected
            .get("seats")
            .and_then(Value::as_array)
            .ok_or("seats")?
            .get(index)
            .ok_or("seat")?;
        assert_eq!(seat.get("stack"), Some(&json!(remaining)));
        assert_eq!(seat.get("handCommitment"), Some(&json!(held)));
        assert_eq!(seat.get("status"), Some(&json!({"type":"active"})));
    }
    Ok(())
}
