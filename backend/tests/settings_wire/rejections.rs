use super::{
    Scenario,
    fixture::{Fixture, envelope, set, settings},
};
use crate::{rooms, socket};
use futures_util::SinkExt;
use openholdem_backend::protocol::{
    errors::ProtocolError,
    events::{CommandStatus, ServerMessage},
};
use serde_json::json;
use tokio_tungstenite::tungstenite::Message;

struct Rejection {
    room: openholdem_backend::ws::RoomIdentity,
    candidate: serde_json::Value,
    token: openholdem_backend::auth::SessionToken,
    revision: u64,
    error: ProtocolError,
}

async fn prepare(
    fixture: &mut Fixture,
    scenario: Scenario,
) -> Result<Rejection, Box<dyn std::error::Error>> {
    let mut room = fixture.create().await?;
    let mut candidate = settings();
    let mut token = fixture.token.clone();
    let mut revision = 0;
    let error = match scenario {
        Scenario::InvalidBounds => {
            set(&mut candidate, "smallBlind", json!("0"))?;
            ProtocolError::InvalidSettings {}
        }
        Scenario::NumericVisuals => {
            set(&mut candidate, "visualsEnabled", json!(true))?;
            ProtocolError::InvalidSettings {}
        }
        Scenario::InvalidTemplate => {
            set(
                &mut candidate,
                "chipMode",
                json!({"type":"custom","startingInventory":[{"denomination":"5","count":800}]}),
            )?;
            ProtocolError::InvalidSettings {}
        }
        Scenario::OtherSeat | Scenario::NonAdmin => {
            let other = fixture.http.fixture.guest().await?;
            let joined = fixture
                .service
                .join(fixture.http.fixture.context(&other), rooms::join(room))
                .await?;
            assert_eq!(joined.handle.seat()?.stack.value(), 2000);
            revision = 1;
            if matches!(scenario, Scenario::NonAdmin) {
                token = other;
                ProtocolError::Forbidden {}
            } else {
                ProtocolError::IllegalAction {}
            }
        }
        Scenario::Foreign => {
            let other = fixture.http.fixture.guest().await?;
            let request = rooms::creation("Foreign", 2)?;
            let foreign = fixture
                .service
                .create(fixture.http.fixture.context(&other), request)
                .await?;
            room.incarnation_id = foreign.admission.handle.identity().incarnation_id;
            ProtocolError::RoomUnavailable {}
        }
        Scenario::Malformed => ProtocolError::InvalidMessage {},
        Scenario::Numeric | Scenario::Automatic | Scenario::Custom => {
            return Err("wrong rejection scenario".into());
        }
    };
    Ok(Rejection {
        room,
        candidate,
        token,
        revision,
        error,
    })
}

pub async fn run(fixture: &mut Fixture, scenario: Scenario) -> rooms::TestResult {
    let Rejection {
        room,
        candidate,
        token,
        revision,
        error,
    } = prepare(fixture, scenario).await?;
    fixture.socket = Some(socket::connect(fixture.http.address, &token).await?);
    if matches!(scenario, Scenario::Malformed) {
        let mut unknown = envelope(room, &settings());
        set(&mut unknown, "unexpected", json!(true))?;
        let mut numeric = settings();
        set(&mut numeric, "startingStack", json!(4000))?;
        for body in [
            "{".to_owned(),
            unknown.to_string(),
            envelope(room, &numeric).to_string(),
        ] {
            fixture
                .socket
                .as_mut()
                .ok_or("socket")?
                .send(Message::Text(body.into()))
                .await?;
            assert!(matches!(
                fixture.receive().await?,
                ServerMessage::Error {
                    error: ProtocolError::InvalidMessage {},
                    ..
                }
            ));
        }
    } else {
        fixture.update(room, candidate).await?;
        match fixture.receive().await? {
            ServerMessage::Error { error: actual, .. } if matches!(scenario, Scenario::Foreign) => {
                assert_eq!(actual, error);
            }
            ServerMessage::CommandResult {
                command_id,
                revision: actual,
                status:
                    CommandStatus::Rejected {
                        error: actual_error,
                    },
                ..
            } => {
                assert_eq!(
                    command_id.0.to_string(),
                    "00000000-0000-0000-0000-000000000020"
                );
                assert_eq!(actual.0.value(), revision);
                assert_eq!(actual_error, error);
            }
            other => return Err(format!("rejection: {other:?}").into()),
        }
    }
    let summary = fixture
        .lobby()
        .await?
        .rooms
        .into_iter()
        .find(|summary| summary.name == "Wire before")
        .ok_or("original room")?;
    assert_eq!(summary.settings.starting_stack.0.value(), 2000);
    assert_eq!(summary.settings.name, "Wire before");
    Ok(())
}
