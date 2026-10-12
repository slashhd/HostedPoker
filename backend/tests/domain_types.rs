//! Checked public domain boundaries and exact wire representations.

use openholdem_backend::engine::{
    ids::{CommandId, HandId, PlayerId, RoomId, TurnId, UserId},
    money::{ChipAmount, Counter, MoneyError, NetDelta, Revision},
    types::{DenominationCount, RoomCount, SeatCount, SolverTableCount},
};
use proptest::prelude::*;

#[test]
fn exact_money_round_trip() -> Result<(), Box<dyn std::error::Error>> {
    let decimals = ["0", "1", "9007199254740993", "9223372036854775807"];

    let results = decimals.map(|decimal| {
        let amount = decimal.parse::<ChipAmount>()?;
        let json = serde_json::to_string(&amount)?;
        Ok::<_, Box<dyn std::error::Error>>((amount, json))
    });

    for (decimal, result) in decimals.into_iter().zip(results) {
        let (amount, json) = result?;
        assert_eq!(json, format!("\"{decimal}\""));
        assert_eq!(serde_json::from_str::<ChipAmount>(&json)?, amount);
    }
    Ok(())
}

#[test]
fn overflow_underflow_and_malformed_amounts_are_rejected() -> Result<(), MoneyError> {
    let maximum = ChipAmount::MAX;
    let one = ChipAmount::new(1)?;
    let malformed = [
        "",
        "-1",
        "+1",
        " 1",
        "1 ",
        "01",
        "1.0",
        "1e3",
        "１",
        "9223372036854775808",
        "18446744073709551616",
    ];

    let arithmetic = [
        maximum.checked_add(one),
        ChipAmount::ZERO.checked_sub(one),
        maximum.checked_mul(2),
        one.checked_mul(u64::MAX),
    ];
    let parsed = malformed.map(str::parse::<ChipAmount>);

    assert_eq!(
        arithmetic,
        [
            Err(MoneyError::Overflow),
            Err(MoneyError::Underflow),
            Err(MoneyError::Overflow),
            Err(MoneyError::Overflow)
        ]
    );
    assert!(parsed.iter().all(Result::is_err));
    for decimal in malformed {
        assert!(serde_json::from_str::<ChipAmount>(&format!("\"{decimal}\"")).is_err());
    }
    Ok(())
}

#[test]
fn zero_and_maximum_arithmetic_boundaries_are_exact() {
    let zero = ChipAmount::ZERO;
    let maximum = ChipAmount::MAX;

    let results = [
        zero.checked_add(zero),
        maximum.checked_add(zero),
        zero.checked_sub(zero),
        maximum.checked_sub(maximum),
        maximum.checked_mul(0),
        maximum.checked_mul(1),
        zero.checked_mul(u64::MAX),
    ];

    assert_eq!(
        results,
        [
            Ok(zero),
            Ok(maximum),
            Ok(zero),
            Ok(zero),
            Ok(zero),
            Ok(maximum),
            Ok(zero)
        ]
    );
    assert_eq!(ChipAmount::new(u64::MAX), Err(MoneyError::OutOfRange));
}

#[test]
fn numeric_json_is_rejected_at_every_exact_quantity_boundary() {
    let inputs = [
        "0",
        "1",
        "9007199254740993",
        "-1",
        "1.5",
        "null",
        "true",
        "[]",
        "{}",
    ];

    let rejected = inputs.map(|json| {
        serde_json::from_str::<ChipAmount>(json).is_err()
            && serde_json::from_str::<NetDelta>(json).is_err()
            && serde_json::from_str::<Counter>(json).is_err()
            && serde_json::from_str::<Revision>(json).is_err()
    });

    assert!(rejected.into_iter().all(|result| result));
}

#[test]
fn signed_net_boundaries_are_exact() -> Result<(), Box<dyn std::error::Error>> {
    let fixtures = [
        (ChipAmount::ZERO, ChipAmount::MAX, "9223372036854775807"),
        (ChipAmount::MAX, ChipAmount::ZERO, "-9223372036854775807"),
        (ChipAmount::MAX, ChipAmount::MAX, "0"),
    ];

    let deltas = fixtures.map(|(start, end, decimal)| (NetDelta::between(start, end), decimal));

    for (delta, decimal) in deltas {
        let delta = delta?;
        assert_eq!(delta.to_string(), decimal);
        assert_eq!(serde_json::to_string(&delta)?, format!("\"{decimal}\""));
        assert_eq!(decimal.parse::<NetDelta>()?, delta);
        assert_eq!(
            serde_json::from_str::<NetDelta>(&format!("\"{decimal}\""))?,
            delta
        );
    }
    Ok(())
}

#[test]
fn invalid_signed_decimals_are_rejected() {
    let inputs = [
        "-9223372036854775808",
        "9223372036854775808",
        "-0",
        "-01",
        "+1",
        " 0",
        "0 ",
        "1.0",
        "",
        "--1",
    ];

    let results = inputs.map(str::parse::<NetDelta>);

    assert!(results.iter().all(Result::is_err));
    assert_eq!(NetDelta::new(i64::MIN), Err(MoneyError::OutOfRange));
}

#[test]
fn revisions_and_counters_preserve_the_full_u64_range() -> Result<(), Box<dyn std::error::Error>> {
    let decimal = "18446744073709551615";

    let revision = decimal.parse::<Revision>()?;
    let counter = decimal.parse::<Counter>()?;

    assert_eq!(revision.value(), u64::MAX);
    assert_eq!(counter.value(), u64::MAX);
    assert_eq!(serde_json::to_string(&revision)?, format!("\"{decimal}\""));
    assert_eq!(serde_json::to_string(&counter)?, format!("\"{decimal}\""));
    assert_eq!(
        serde_json::from_str::<Revision>(&format!("\"{decimal}\""))?,
        revision
    );
    assert_eq!(
        serde_json::from_str::<Counter>(&format!("\"{decimal}\""))?,
        counter
    );
    assert_eq!(revision.checked_next(), Err(MoneyError::Overflow));
    assert_eq!(
        counter.checked_add(Counter::new(1)),
        Err(MoneyError::Overflow)
    );
    for malformed in ["18446744073709551616", "-1", "01", " 1", "+1"] {
        assert!(malformed.parse::<Revision>().is_err());
        assert!(malformed.parse::<Counter>().is_err());
    }
    Ok(())
}

#[test]
fn count_limits_reject_out_of_range_and_non_integer_json() -> Result<(), Box<dyn std::error::Error>>
{
    let seats = [1, 2, 10, 11].map(SeatCount::new);
    let denominations = [0, 1, 8, 9].map(DenominationCount::new);
    let rooms = [0, 128, 129].map(RoomCount::new);
    let cache = [0, 8, 9].map(SolverTableCount::new);

    assert_eq!(
        seats.map(|result| result.is_ok()),
        [false, true, true, false]
    );
    assert_eq!(
        denominations.map(|result| result.is_ok()),
        [false, true, true, false]
    );
    assert_eq!(rooms.map(|result| result.is_ok()), [true, true, false]);
    assert_eq!(cache.map(|result| result.is_ok()), [true, true, false]);
    assert_eq!(serde_json::to_string(&SeatCount::new(6)?)?, "6");
    for invalid in ["\"6\"", "-1", "6.0", "4294967296", "11"] {
        assert!(serde_json::from_str::<SeatCount>(invalid).is_err());
    }
    assert!(serde_json::from_str::<DenominationCount>("9").is_err());
    assert!(serde_json::from_str::<RoomCount>("129").is_err());
    assert!(serde_json::from_str::<SolverTableCount>("9").is_err());
    Ok(())
}

#[test]
fn typed_uuid_json_round_trips_and_rejects_invalid_values() -> Result<(), Box<dyn std::error::Error>>
{
    let text = "550e8400-e29b-41d4-a716-446655440000";
    let json = format!("\"{text}\"");

    macro_rules! check_id {
        ($id:ty) => {{
            let id = text.parse::<$id>()?;
            assert_eq!(id.to_string(), text);
            assert_eq!(serde_json::to_string(&id)?, json);
            assert_eq!(serde_json::from_str::<$id>(&json)?, id);
            assert_eq!(<$id>::from_uuid(*id.as_uuid()), id);
            for invalid in [
                "123",
                "null",
                "[]",
                "\"invalid\"",
                "\"550e8400-e29b-41d4-a716-44665544000g\"",
            ] {
                assert!(serde_json::from_str::<$id>(invalid).is_err());
            }
        }};
    }

    check_id!(PlayerId);
    check_id!(UserId);
    check_id!(RoomId);
    check_id!(HandId);
    check_id!(TurnId);
    check_id!(CommandId);
    Ok(())
}

proptest! {
    #[test]
    fn decimal_round_trip_preserves_value_when_amount_is_valid(value in 0u64..=9_223_372_036_854_775_807) {
        let decimal = value.to_string();

        let amount = decimal.parse::<ChipAmount>()?;

        prop_assert_eq!(amount.value(), value);
        prop_assert_eq!(amount.to_string(), decimal);
    }

    #[test]
    fn checked_arithmetic_matches_wide_oracle_when_operands_are_valid(left in 0u64..=9_223_372_036_854_775_807, right in 0u64..=9_223_372_036_854_775_807, factor in any::<u64>()) {
        let left_amount = ChipAmount::new(left)?;
        let right_amount = ChipAmount::new(right)?;
        let limit = u128::from(ChipAmount::MAX.value());

        let sum = left_amount.checked_add(right_amount);
        let difference = left_amount.checked_sub(right_amount);
        let product = left_amount.checked_mul(factor);

        prop_assert_eq!(sum.map(ChipAmount::value).ok(), u64::try_from(u128::from(left) + u128::from(right)).ok().filter(|value| u128::from(*value) <= limit));
        prop_assert_eq!(difference.map(ChipAmount::value).ok(), left.checked_sub(right));
        prop_assert_eq!(product.map(ChipAmount::value).ok(), u64::try_from(u128::from(left) * u128::from(factor)).ok().filter(|value| u128::from(*value) <= limit));
    }

    #[test]
    fn signed_delta_matches_wide_oracle_when_stacks_are_valid(start in 0u64..=9_223_372_036_854_775_807, end in 0u64..=9_223_372_036_854_775_807) {
        let start_stack = ChipAmount::new(start)?;
        let end_stack = ChipAmount::new(end)?;

        let delta = NetDelta::between(start_stack, end_stack)?;

        prop_assert_eq!(i128::from(delta.value()), i128::from(end) - i128::from(start));
        prop_assert_eq!(delta.to_string().parse::<NetDelta>()?, delta);
    }
}
