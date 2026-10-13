use super::support::{Action, FakeEngine, View, finish, player, start};
use openholdem_backend::{
    engine::{errors::EngineError, traits::GameEngine},
    protocol::adapter::RoomAdapter,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
enum ClientAction {
    Complete {},
    Invalid {},
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct ClientView {
    recipient: String,
    completed: bool,
    private_value: Option<u32>,
}

struct Adapter;

impl RoomAdapter<FakeEngine> for Adapter {
    type ClientAction = ClientAction;
    type ClientView = ClientView;

    fn decode_action(action: ClientAction) -> Result<Action, EngineError> {
        match action {
            ClientAction::Complete {} => Ok(Action::Complete),
            ClientAction::Invalid {} => Err(EngineError::IllegalAction),
        }
    }

    fn encode_view(view: View) -> ClientView {
        ClientView {
            recipient: view.recipient.to_string(),
            completed: view.completed,
            private_value: view.private_value,
        }
    }
}

#[test]
fn typed_adapter_projects_each_recipient_before_encoding() -> Result<(), EngineError> {
    let mut engine = FakeEngine::default();
    engine.private_values.insert(player(1), 111);
    engine.private_values.insert(player(2), 222);
    engine.start_hand(start(1)?)?;
    Adapter::apply_action(&mut engine, player(1), ClientAction::Complete {})?;
    assert!(!Adapter::project_for(&engine, player(1))?.completed);
    finish(&mut engine)?;

    let views = [player(1), player(2)].map(|recipient| Adapter::project_for(&engine, recipient));

    assert_eq!(
        views,
        [
            Ok(ClientView {
                recipient: player(1).to_string(),
                completed: true,
                private_value: Some(111),
            }),
            Ok(ClientView {
                recipient: player(2).to_string(),
                completed: true,
                private_value: Some(222),
            }),
        ]
    );
    Ok(())
}

#[test]
fn serialized_projection_contains_only_recipient_private_value()
-> Result<(), Box<dyn std::error::Error>> {
    let mut engine = FakeEngine::default();
    engine.private_values.insert(player(1), 111);
    engine.private_values.insert(player(2), 222);
    engine.start_hand(start(1)?)?;

    let payload = serde_json::to_value(Adapter::project_for(&engine, player(2))?)?;

    assert_eq!(
        payload,
        serde_json::json!({
            "recipient": player(2).to_string(),
            "completed": false,
            "private_value": 222,
        })
    );
    Ok(())
}

#[test]
fn fake_transport_rejects_client_supplied_identity_and_awards() {
    for payload in [
        r#"{"type":"Complete","playerId":"forged"}"#,
        r#"{"type":"Complete","award":"999"}"#,
    ] {
        let result = serde_json::from_str::<ClientAction>(payload);

        assert!(result.is_err());
    }
}

#[test]
fn invalid_adapter_action_preserves_engine_state() -> Result<(), EngineError> {
    let mut engine = FakeEngine::default();
    engine.start_hand(start(1)?)?;

    let result = Adapter::apply_action(&mut engine, player(1), ClientAction::Invalid {});

    assert_eq!(result, Err(EngineError::IllegalAction));
    assert_eq!(engine.lifecycle.playing()?, &start(1)?);
    Ok(())
}
