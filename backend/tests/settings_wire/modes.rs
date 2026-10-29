use super::Scenario;
use super::fixture::{Fixture, set, settings};
use crate::{rooms, socket};
use openholdem_backend::protocol::events::{CommandStatus, ServerMessage};
use serde_json::json;

pub async fn run(fixture: &mut Fixture, mode: Scenario) -> rooms::TestResult {
    let room = fixture.create().await?;
    let before = fixture
        .lobby()
        .await?
        .rooms
        .into_iter()
        .next()
        .ok_or("room summary")?;
    fixture.socket = Some(socket::connect(fixture.http.address, &fixture.token).await?);
    let initial = fixture.snapshot(room).await?;
    let mut candidate = settings();
    let expected = match mode {
        Scenario::Numeric => None,
        Scenario::Automatic => {
            set(&mut candidate, "chipMode", json!({"type":"automatic"}))?;
            set(&mut candidate, "visualsEnabled", json!(true))?;
            Some(vec![
                (1, 20),
                (5, 11),
                (25, 1),
                (100, 4),
                (500, 1),
                (1000, 3),
            ])
        }
        Scenario::Custom => {
            set(
                &mut candidate,
                "chipMode",
                json!({"type":"custom","startingInventory":[{"denomination":"1","count":0},{"denomination":"3","count":800}]}),
            )?;
            set(&mut candidate, "visualsEnabled", json!(true))?;
            set(&mut candidate, "startingStack", json!("2400"))?;
            Some(vec![(1, 0), (3, 800)])
        }
        Scenario::InvalidBounds
        | Scenario::NumericVisuals
        | Scenario::InvalidTemplate
        | Scenario::OtherSeat
        | Scenario::NonAdmin
        | Scenario::Foreign
        | Scenario::Malformed => return Err("wrong modes scenario".into()),
    };

    fixture.update(room, candidate).await?;

    match fixture.receive().await? {
        ServerMessage::CommandResult {
            command_id,
            revision,
            status: CommandStatus::Accepted {},
            ..
        } => {
            assert_eq!(
                command_id.0.to_string(),
                "00000000-0000-0000-0000-000000000020"
            );
            assert_eq!(revision.0.value(), 1);
        }
        other => {
            return Err(
                format!("expected applied settings Accepted(1), received {other:?}").into(),
            );
        }
    }
    let snapshot = fixture.snapshot(room).await?;
    assert_eq!(
        (snapshot.room_id, snapshot.incarnation_id, snapshot.admin_id),
        (initial.room_id, initial.incarnation_id, initial.admin_id)
    );
    let seat = snapshot.seats.first().ok_or("seat")?;
    let old = initial.seats.first().ok_or("old seat")?;
    assert_eq!(
        (seat.player_id, seat.seat_index),
        (old.player_id, old.seat_index)
    );
    let amount = if matches!(mode, Scenario::Custom) {
        2400
    } else {
        4000
    };
    assert_eq!(seat.stack.0.value(), amount);
    let counts = seat.inventory.as_ref().map(|inventory| {
        inventory
            .iter()
            .map(|chip| (chip.denomination.0.value(), u32::from(chip.count)))
            .collect::<Vec<_>>()
    });
    assert_eq!(counts, expected);
    if matches!(mode, Scenario::Custom) {
        assert_eq!(
            (
                snapshot.settings.min_buy_in.0.value(),
                snapshot.settings.max_buy_in.0.value()
            ),
            (2400, 2400)
        );
    }
    coherent_lobby(fixture, (&before.code, &snapshot.settings)).await?;
    Ok(())
}

async fn coherent_lobby(
    fixture: &Fixture,
    expected: (
        &str,
        &openholdem_backend::protocol::dto::settings::RoomSettings,
    ),
) -> rooms::TestResult {
    let after = fixture
        .lobby()
        .await?
        .rooms
        .into_iter()
        .next()
        .ok_or("after summary")?;
    assert_eq!(after.code, expected.0);
    assert_eq!(&after.settings, expected.1);
    assert_eq!(u32::from(after.occupied_seats), 1);
    Ok(())
}
