//! Scalar and nested-field rejection at the transport boundary.

use std::error::Error;

use openholdem_backend::protocol::{
    dto::{
        ClientMessage, PlayerAction,
        counts::{ChipCount, SeatCount, SeatIndex},
        parse_client_message,
        scalars::{ChipAmount, Counter, NetDelta, PlayerId, Revision},
        views::VisibleCard,
    },
    errors::ProtocolError,
    events::ServerMessage,
    export::{Fixtures, fixtures},
};
use serde_json::json;

#[test]
fn player_action_rejects_missing_revision() -> Result<(), Box<dyn Error>> {
    let mut input = serde_json::to_value(fixtures()?.client.remove(3))?;
    input
        .as_object_mut()
        .ok_or("invalid action fixture")?
        .remove("revision");

    let result = parse_client_message(&input.to_string());

    assert_eq!(result, Err(ProtocolError::InvalidMessage {}));
    Ok(())
}

#[test]
fn player_action_rejects_numeric_and_noncanonical_revision() -> Result<(), Box<dyn Error>> {
    for revision in [
        json!(0),
        json!(-1),
        json!("-1"),
        json!("01"),
        json!("18446744073709551616"),
    ] {
        let mut input = serde_json::to_value(fixtures()?.client.remove(3))?;
        input
            .as_object_mut()
            .ok_or("invalid action fixture")?
            .insert("revision".into(), revision.clone());

        let result = parse_client_message(&input.to_string());

        assert_eq!(result, Err(ProtocolError::InvalidMessage {}), "{revision}");
    }
    Ok(())
}

#[test]
fn player_action_round_trips_zero_and_maximum_revision() -> Result<(), Box<dyn Error>> {
    for revision in ["0", "18446744073709551615"] {
        let mut input = serde_json::to_value(fixtures()?.client.remove(3))?;
        input
            .as_object_mut()
            .ok_or("invalid action fixture")?
            .insert("revision".into(), json!(revision));

        let parsed = parse_client_message(&input.to_string())?;

        assert_eq!(serde_json::to_value(&parsed)?, input);
        assert_eq!(serde_json::from_value::<ClientMessage>(input)?, parsed);
    }
    Ok(())
}

#[test]
fn exact_scalar_boundaries_round_trip_when_canonical() -> Result<(), Box<dyn Error>> {
    for text in ["0", "9007199254740993", "9223372036854775807"] {
        let input = json!(text);

        let parsed: ChipAmount = serde_json::from_value(input.clone())?;

        assert_eq!(serde_json::to_value(parsed)?, input);
    }
    for text in [
        "0",
        "-9007199254740993",
        "-9223372036854775807",
        "9223372036854775807",
    ] {
        let input = json!(text);

        let parsed: NetDelta = serde_json::from_value(input.clone())?;

        assert_eq!(serde_json::to_value(parsed)?, input);
    }
    let input = json!("18446744073709551615");

    let counter: Counter = serde_json::from_value(input.clone())?;
    let revision: Revision = serde_json::from_value(input.clone())?;

    assert_eq!(serde_json::to_value(counter)?, input);
    assert_eq!(serde_json::to_value(revision)?, input);
    Ok(())
}

#[test]
fn scalar_overflow_and_noncanonical_text_are_rejected() {
    for input in [
        json!(0),
        json!(9_007_199_254_740_993_u64),
        json!("01"),
        json!("+1"),
        json!("1e2"),
        json!("1\n"),
        json!("-0"),
        json!(null),
    ] {
        let results = [
            serde_json::from_value::<ChipAmount>(input.clone()).is_err(),
            serde_json::from_value::<NetDelta>(input.clone()).is_err(),
            serde_json::from_value::<Counter>(input.clone()).is_err(),
            serde_json::from_value::<Revision>(input).is_err(),
        ];

        assert!(results.into_iter().all(|rejected| rejected));
    }
    assert!(serde_json::from_value::<ChipAmount>(json!("9223372036854775808")).is_err());
    assert!(serde_json::from_value::<NetDelta>(json!("-9223372036854775808")).is_err());
    assert!(serde_json::from_value::<Counter>(json!("18446744073709551616")).is_err());
    assert!(serde_json::from_value::<Revision>(json!("18446744073709551616")).is_err());
}

#[test]
fn numeric_counts_reject_out_of_range_values() {
    for input in [json!(-1), json!(4_294_967_296_u64), json!(0.5), json!("1")] {
        let result = serde_json::from_value::<ChipCount>(input);

        assert!(result.is_err());
    }
    assert!(serde_json::from_value::<ChipCount>(json!(u32::MAX)).is_ok());
    assert!(serde_json::from_value::<SeatIndex>(json!(10)).is_err());
    assert!(serde_json::from_value::<SeatCount>(json!(1)).is_err());
}

#[test]
fn identities_and_card_faces_reject_noncanonical_input() {
    for input in [
        json!("00000000000000000000000000000001"),
        json!("00000000-0000-0000-0000-00000000000A"),
        json!("credential"),
        json!(1),
    ] {
        let result = serde_json::from_value::<PlayerId>(input);

        assert!(result.is_err());
    }
    for input in [json!("As\n"), json!("10h"), json!("AX"), json!(["As"])] {
        let result = serde_json::from_value::<VisibleCard>(input);

        assert!(result.is_err());
    }
}

#[test]
fn every_action_accepts_only_its_explicit_fields() -> Result<(), Box<dyn Error>> {
    for input in [
        json!({"type": "fold"}),
        json!({"type": "check"}),
        json!({"type": "call", "paymentSelection": null}),
        json!({"type": "all_in", "paymentSelection": null}),
        json!({"type": "bet", "toAmount": "40", "paymentSelection": null}),
        json!({"type": "raise", "toAmount": "60", "paymentSelection": null}),
    ] {
        let valid = serde_json::from_value::<PlayerAction>(input.clone());
        let mut injected = input;
        injected
            .as_object_mut()
            .ok_or("invalid action fixture")?
            .insert("award".into(), json!("1000"));

        let invalid = serde_json::from_value::<PlayerAction>(injected);

        assert!(valid.is_ok());
        assert!(invalid.is_err());
    }
    Ok(())
}

#[test]
fn private_state_fields_are_rejected_inside_server_snapshots() -> Result<(), Box<dyn Error>> {
    let examples = serde_json::to_value(fixtures()?)?;
    let snapshot = examples
        .pointer("/server/3")
        .ok_or("missing snapshot fixture")?;
    for pointer in [
        "/snapshot/deck",
        "/snapshot/seed",
        "/snapshot/burns",
        "/snapshot/seats/0/holeCards",
        "/snapshot/settings/password",
        "/snapshot/recipient/opponentCards",
    ] {
        let mut input = snapshot.clone();
        let (parent, field) = pointer.rsplit_once('/').ok_or("invalid test pointer")?;
        input
            .pointer_mut(parent)
            .and_then(serde_json::Value::as_object_mut)
            .ok_or("missing fixture parent")?
            .insert(field.into(), json!(["Qc", "Qh"]));

        let result = serde_json::from_value::<ServerMessage>(input);

        assert!(result.is_err(), "{pointer}");
    }
    let round_trip: Fixtures = serde_json::from_value(examples)?;
    assert_eq!(round_trip, fixtures()?);
    Ok(())
}
