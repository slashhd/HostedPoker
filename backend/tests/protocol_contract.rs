//! Cross-language wire contracts and deterministic generated artifacts.

use std::{error::Error, path::Path};

use openholdem_backend::protocol::{
    dto::{
        ClientMessage, parse_client_message,
        rest::{RestRequest, parse_rest_request},
    },
    errors::ProtocolError,
    export::{Fixtures, artifacts, fixtures},
};
use serde_json::json;

#[test]
fn blind_seats_require_exact_bounded_shape_or_explicit_null() -> Result<(), Box<dyn Error>> {
    use openholdem_backend::protocol::{dto::views::RoomSnapshot, events::ServerMessage};
    let snapshot = fixtures()?
        .server
        .into_iter()
        .find_map(|message| match message {
            ServerMessage::RoomSnapshot { snapshot, .. } => Some(snapshot),
            _ => None,
        })
        .ok_or("snapshot fixture")?;
    let encoded = serde_json::to_value(snapshot)?;
    assert_eq!(encoded.get("blinds"), Some(&json!({"small":0,"big":1})));
    for blinds in [json!(null), json!({"small":9,"big":0})] {
        let mut value = encoded.clone();
        *value.get_mut("blinds").ok_or("blinds fixture")? = blinds;
        assert!(serde_json::from_value::<RoomSnapshot>(value).is_ok());
    }
    for blinds in [
        json!({"small":0}),
        json!({"small":0,"big":10}),
        json!({"small":-1,"big":1}),
        json!({"small":"0","big":1}),
        json!({"small":0,"big":1,"button":0}),
    ] {
        let mut value = encoded.clone();
        *value.get_mut("blinds").ok_or("blinds fixture")? = blinds;
        assert!(serde_json::from_value::<RoomSnapshot>(value).is_err());
    }
    let mut missing = encoded;
    missing
        .as_object_mut()
        .ok_or("snapshot object")?
        .remove("blinds");
    assert!(serde_json::from_value::<RoomSnapshot>(missing).is_err());
    Ok(())
}

#[test]
fn guest_stats_error_round_trips_without_saved_history() -> Result<(), Box<dyn Error>> {
    use openholdem_backend::protocol::dto::{counts::V1, rest::RestResponse};
    let response = RestResponse::Error {
        protocol_version: V1,
        error: ProtocolError::GuestStatsUnavailable {},
    };
    let encoded = serde_json::to_value(&response)?;
    assert_eq!(
        encoded,
        json!({"type":"error","protocolVersion":1,"error":{"type":"GUEST_STATS_UNAVAILABLE"}})
    );
    assert_eq!(serde_json::from_value::<RestResponse>(encoded)?, response);
    assert!(serde_json::from_value::<RestResponse>(json!({"type":"error","protocolVersion":1,"error":{"type":"GUEST_STATS_UNAVAILABLE","stats":{}}})).is_err());
    Ok(())
}

#[test]
fn generated_contract_matches_serialized_fixtures() -> Result<(), Box<dyn Error>> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../frontend/src/types/generated");
    let expected = artifacts()?;

    let regenerated = artifacts()?;

    assert_eq!(regenerated, expected);
    assert!(!expected.is_empty());
    for (name, contents) in expected {
        assert_eq!(
            std::fs::read(directory.join(&name))?,
            contents.as_bytes(),
            "{name}"
        );
    }
    let examples = fixtures()?;
    let encoded = serde_json::to_string(&examples)?;
    assert_eq!(serde_json::from_str::<Fixtures>(&encoded)?, examples);
    for command in examples.client {
        let encoded = serde_json::to_string(&command)?;
        assert_eq!(parse_client_message(&encoded)?, command);
    }
    let value = serde_json::to_value(fixtures()?)?;
    assert_eq!(
        value.pointer("/client/3/action/toAmount"),
        Some(&json!("9007199254740993"))
    );
    assert_eq!(value.pointer("/server/0/protocolVersion"), Some(&json!(1)));
    Ok(())
}

#[test]
fn invalid_version_identity_fields_and_numeric_money_are_rejected() -> Result<(), Box<dyn Error>> {
    let valid = json!({
        "protocolVersion": 1, "commandId": "00000000-0000-0000-0000-000000000001",
        "type": "player_action", "roomId": "00000000-0000-0000-0000-000000000002",
        "incarnationId": "00000000-0000-0000-0000-000000000003",
        "handId": "00000000-0000-0000-0000-000000000004",
        "turnId": "00000000-0000-0000-0000-000000000005",
        "revision": "0",
        "action": { "type": "raise", "toAmount": "9007199254740993", "paymentSelection": null }
    });
    let mut invalid_version = valid.clone();
    *invalid_version
        .get_mut("protocolVersion")
        .ok_or("missing version fixture")? = json!(2);
    let mut identity = valid.clone();
    identity
        .as_object_mut()
        .ok_or("invalid identity fixture")?
        .insert(
            "playerId".into(),
            json!("00000000-0000-0000-0000-000000000099"),
        );
    let mut numeric = valid.clone();
    *numeric
        .pointer_mut("/action/toAmount")
        .ok_or("missing amount fixture")? = json!(9_007_199_254_740_993_u64);
    let mut outcome = valid.clone();
    outcome
        .get_mut("action")
        .and_then(serde_json::Value::as_object_mut)
        .ok_or("missing action fixture")?
        .insert("award".into(), json!("999"));

    let version_result = parse_client_message(&invalid_version.to_string());
    let results =
        [identity, numeric, outcome].map(|input| parse_client_message(&input.to_string()));

    assert_eq!(
        version_result,
        Err(ProtocolError::ProtocolMismatch {
            supported_version: 1
        })
    );
    assert!(
        results
            .iter()
            .all(|result| *result == Err(ProtocolError::InvalidMessage {}))
    );
    assert!(serde_json::from_value::<ClientMessage>(invalid_version).is_err());
    assert!(parse_client_message(&valid.to_string()).is_ok());
    Ok(())
}

#[test]
fn rest_version_and_principal_injection_are_rejected() {
    let inputs = [
        (
            json!({"type": "guest", "protocolVersion": 2}),
            ProtocolError::ProtocolMismatch {
                supported_version: 1,
            },
        ),
        (
            json!({"type": "guest", "protocolVersion": 1, "userId": "forged"}),
            ProtocolError::InvalidMessage {},
        ),
        (
            json!({"type": "guest", "protocolVersion": "1"}),
            ProtocolError::InvalidMessage {},
        ),
    ];

    for (input, expected) in inputs {
        let result = parse_rest_request(&input.to_string());

        assert_eq!(result, Err(expected));
    }
    assert!(
        serde_json::from_value::<RestRequest>(json!({"type": "guest", "protocolVersion": 1}))
            .is_ok()
    );
}

#[test]
fn malformed_versions_are_invalid_messages_when_not_unsigned_integers() {
    for version in [
        json!(null),
        json!("1"),
        json!(-1),
        json!(1.5),
        json!(4_294_967_296_u64),
    ] {
        let input = json!({"type": "guest", "protocolVersion": version});

        let result = parse_rest_request(&input.to_string());

        assert_eq!(result, Err(ProtocolError::InvalidMessage {}));
    }
    let input = json!({"type": "guest"});

    let result = parse_rest_request(&input.to_string());

    assert_eq!(result, Err(ProtocolError::InvalidMessage {}));
}
