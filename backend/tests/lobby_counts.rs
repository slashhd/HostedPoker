//! Checked numeric metadata at the multipart boundary.
use openholdem_backend::protocol::dto::counts::{LobbyPartCount, LobbyPartIndex, LobbyRoomCount};

#[test]
fn lobby_metadata_accepts_only_bounded_integer_counts() -> Result<(), Box<dyn std::error::Error>> {
    for (value, valid) in [(0, true), (127, true), (128, false)] {
        assert_eq!(
            serde_json::from_value::<LobbyPartIndex>(serde_json::json!(value)).is_ok(),
            valid
        );
    }
    for (value, valid) in [(0, false), (1, true), (128, true), (129, false)] {
        assert_eq!(
            serde_json::from_value::<LobbyPartCount>(serde_json::json!(value)).is_ok(),
            valid
        );
    }
    for (value, valid) in [(0, true), (128, true), (129, false)] {
        assert_eq!(
            serde_json::from_value::<LobbyRoomCount>(serde_json::json!(value)).is_ok(),
            valid
        );
    }
    for value in [
        serde_json::json!(-1),
        serde_json::json!(0.5),
        serde_json::json!("1"),
        serde_json::Value::Null,
    ] {
        assert!(serde_json::from_value::<LobbyPartIndex>(value.clone()).is_err());
        assert!(serde_json::from_value::<LobbyPartCount>(value.clone()).is_err());
        assert!(serde_json::from_value::<LobbyRoomCount>(value).is_err());
    }
    assert_eq!(
        serde_json::to_value(LobbyPartCount::try_from(128)?)?,
        serde_json::json!(128)
    );
    Ok(())
}
