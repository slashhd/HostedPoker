use super::{
    Scenario,
    fixture::{Fixture, Result},
};
use openholdem_backend::protocol::{
    dto::views::{Phase, SeatStatus},
    errors::ProtocolError,
    events::{ChangeKind, CommandStatus, ServerMessage},
};
use serde_json::json;

pub async fn sit_out(fixture: &mut Fixture) -> Result {
    fixture.setup(3).await?;
    let before = fixture.snapshot(1).await?;
    assert!(before.blinds.is_none());

    let (revision, _) = fixture
        .command(1, json!({"type":"set_sit_out","sitOut":true}))
        .await?;

    assert_eq!(revision, before.revision.0.checked_next()?);
    fixture.command(0, json!({"type":"start"})).await?;
    let excluded = fixture.snapshot(1).await?;
    assert_eq!(excluded.recipient.own_cards, []);
    assert_eq!(excluded.recipient.legal_actions, []);
    let seat = excluded
        .seats
        .iter()
        .find(|seat| seat.player_id == excluded.recipient.player_id)
        .ok_or("seat")?;
    assert_eq!(seat.status, SeatStatus::SittingOut {});
    assert_eq!(seat.stack.0.value(), 2000);
    assert_eq!(
        excluded
            .seats
            .iter()
            .filter(|seat| seat.status == SeatStatus::Active {})
            .count(),
        2
    );
    assert_eq!(
        serde_json::to_value(&excluded.blinds)?,
        json!({"small":0,"big":2})
    );
    for index in [0, 2] {
        let dealt = fixture.snapshot(index).await?;
        assert_eq!(dealt.recipient.own_cards.len(), 2);
        assert_eq!(dealt.blinds, excluded.blinds);
    }
    let (status, body) = fixture
        .http
        .get(fixture.tokens.first(), "/api/v1/rooms")
        .await?;
    let listing = crate::http::snapshot(status, serde_json::from_str(&body)?)?;
    let summary = listing.rooms.first().ok_or("summary")?;
    assert_eq!(u32::from(summary.occupied_seats), 3);
    Ok(())
}

pub async fn sit_in(f: &mut Fixture) -> Result {
    f.setup(3).await?;
    f.command(1, json!({"type":"set_sit_out","sitOut":true}))
        .await?;
    f.reconnect(1).await?;
    let before = f.snapshot(1).await?;
    assert_eq!(before.seats.get(1).ok_or("seat")?.stack.0.value(), 2000);

    f.command(1, json!({"type":"set_sit_out","sitOut":false}))
        .await?;

    f.command(0, json!({"type":"start"})).await?;
    let after = f.snapshot(1).await?;
    assert_eq!(after.recipient.own_cards.len(), 2);
    assert_eq!(after.seats.len(), before.seats.len());
    assert_eq!(
        after
            .seats
            .iter()
            .map(|s| s.stack.0.value() + s.hand_commitment.0.value())
            .sum::<u64>(),
        6000
    );
    Ok(())
}

pub async fn repeat(f: &mut Fixture) -> Result {
    f.setup_native(3).await?;
    f.command(0, json!({"type":"start"})).await?;
    f.command(1, json!({"type":"set_sit_out","sitOut":true}))
        .await?;
    let before = f.native().await?;
    let (revision, publication) = f
        .command(1, json!({"type":"set_sit_out","sitOut":true}))
        .await?;
    assert!(publication.is_none());
    assert_eq!(revision, before.revision);
    let barrier = f.snapshot(1).await?;
    assert_eq!(barrier.revision.0, revision);
    let after = f.native().await?;
    assert_eq!(after.turn, before.turn);
    assert_eq!(after.view, before.view);
    Ok(())
}

pub async fn turn(f: &mut Fixture, scenario: Scenario) -> Result {
    f.setup_native(3).await?;
    f.command(0, json!({"type":"start"})).await?;
    let before = f.native().await?;
    let original = before.turn.ok_or("turn")?;
    assert_eq!(original.player, f.table.as_ref().ok_or("table")?.player(1)?);
    tokio::time::pause();
    tokio::time::advance(std::time::Duration::from_secs(29)).await;
    let at29 = f.native().await?;
    tokio::time::resume();
    assert_eq!(at29.turn, before.turn);
    let index = match scenario {
        Scenario::Current => 1,
        Scenario::Noncurrent => 2,
        _ => return Err("turn scenario".into()),
    };

    f.command(index, json!({"type":"set_sit_out","sitOut":true}))
        .await?;

    let after = f.native().await?;
    assert_eq!(after.turn, before.turn);
    assert_eq!(after.view, before.view);
    tokio::time::pause();
    tokio::time::advance(
        original
            .deadline
            .duration_since(tokio::time::Instant::now()),
    )
    .await;
    tokio::time::resume();
    let socket = f.sockets.get_mut(index).ok_or("socket")?;
    let timeout = loop {
        if let ServerMessage::RoomUpdated { snapshot, .. } = super::fixture::receive(socket).await?
            && snapshot.revision.0 > after.revision
        {
            break snapshot;
        }
    };
    assert_ne!(timeout.turn.map(|t| t.turn_id.0), Some(original.id));
    assert_eq!(
        f.native()
            .await?
            .view
            .seats
            .iter()
            .find(|s| s.player_id == original.player)
            .ok_or("timed out")?
            .status,
        openholdem_backend::engine::nlhe::view::SeatStatus::Folded
    );
    Ok(())
}

pub async fn pending(f: &mut Fixture, scenario: Scenario) -> Result {
    f.setup_native(3).await?;
    f.command(0, json!({"type":"start"})).await?;
    let mut all_in = None;
    let index = match scenario {
        Scenario::AllIn => {
            all_in = Some(super::accounting::AllInProof::arrange(f).await?);
            1
        }
        Scenario::Pending | Scenario::Failed => {
            f.table.as_ref().ok_or("table")?.fold().await?;
            f.table.as_ref().ok_or("table")?.fold().await?;
            1
        }
        _ => return Err("pending scenario".into()),
    };
    let request = f.receipt().await?;
    let frozen = request.outcome().clone();
    let before = f.native().await?;
    if let Some(proof) = all_in {
        proof.check(&frozen, &before.view)?;
    }
    if matches!(scenario, Scenario::Failed) {
        assert!(request.fail());
        completed(f, false).await?;
    } else {
        match scenario {
            Scenario::Pending => {
                f.command(1, json!({"type":"set_sit_out","sitOut":true}))
                    .await?;
            }
            Scenario::AllIn => {}
            _ => return Err("commit scenario".into()),
        }
        assert_eq!(f.native().await?.view, before.view);
        assert_eq!(frozen.start().participants().len(), 3);
        assert!(request.acknowledge(frozen.identity()));
        completed(f, true).await?;
        let target = before.view.seats.get(index).ok_or("seat")?.player_id;
        assert_eq!(
            f.snapshot(index)
                .await?
                .seats
                .iter()
                .find(|s| s.player_id.0 == target)
                .ok_or("seat")?
                .status,
            SeatStatus::SittingOut {}
        );
        return Ok(());
    }
    let before = f.native().await?;
    assert_eq!(before.phase, Phase::PersistenceFailed {});
    f.command(1, json!({"type":"set_sit_out","sitOut":true}))
        .await?;
    assert_eq!(f.native().await?.view, before.view);
    Ok(())
}

async fn completed(f: &mut Fixture, committed: bool) -> Result {
    let socket = f.sockets.get_mut(0).ok_or("socket")?;
    loop {
        if let ServerMessage::RoomUpdated {
            change_kind,
            snapshot,
            ..
        } = super::fixture::receive(socket).await?
        {
            if committed && change_kind == ChangeKind::HandCompleted {
                return Ok(());
            }
            if !committed && matches!(snapshot.phase, Phase::PersistenceFailed {}) {
                return Ok(());
            }
        }
    }
}

pub async fn closed(f: &mut Fixture) -> Result {
    f.setup_native(3).await?;
    f.command(0, json!({"type":"start"})).await?;
    f.command(0, json!({"type":"close"})).await?;
    let before = f.native().await?;
    let id = f
        .send(1, json!({"type":"set_sit_out","sitOut":true}))
        .await?;
    loop {
        if let ServerMessage::CommandResult {
            command_id,
            status,
            revision,
            ..
        } = super::fixture::receive(f.sockets.get_mut(1).ok_or("socket")?).await?
        {
            assert_eq!(*command_id.0.as_uuid(), id);
            assert_eq!(
                status,
                CommandStatus::Rejected {
                    error: ProtocolError::RoomUnavailable {}
                }
            );
            assert_eq!(revision.0, before.revision);
            break;
        }
    }
    assert_eq!(f.native().await?.view, before.view);
    Ok(())
}
