use super::{
    settings_wire_fixture::{BOUND, Fixture, Result},
    settings_wire_tests::Case,
};
use std::sync::Arc;

pub(super) async fn stop(fixture: &mut Fixture, case: Case) -> Result {
    fixture.command("update_settings", 20).await?;
    fixture.entered().await?;
    if matches!(case, Case::AfterSend | Case::ShutdownAfterSend) {
        tokio::time::timeout(BOUND, fixture.probe.completion()).await?;
    }
    let session = fixture.auth.authenticate(fixture.token.clone()).await?;
    let member = fixture.registry.member(&session, fixture.room)?;
    let (state, slots, owner) = {
        let owner = fixture.owner.take().ok_or("owner")?;
        (
            Arc::downgrade(&owner.state),
            Arc::clone(&owner.slots),
            owner,
        )
    };
    let (done, receiver) = tokio::sync::oneshot::channel();
    let runtime = tokio::runtime::Handle::current();
    fixture.stop_done = Some(receiver);
    fixture.stop_thread = Some(std::thread::spawn(move || {
        let result = if matches!(
            case,
            Case::Shutdown | Case::ShutdownBeforeGate | Case::ShutdownAfterSend
        ) {
            let mut owner = owner;
            runtime
                .block_on(owner.shutdown())
                .map(|pending| assert!(pending.is_empty()))
                .map_err(|error| error.to_string())
        } else {
            drop(owner);
            Ok(())
        };
        drop(done.send(result));
    }));
    tokio::time::timeout(BOUND, fixture.probe.stopping()).await?;
    assert!(slots.is_closed());
    assert_eq!(fixture.registry.jobs.available_permits(), 127);
    assert!(
        fixture
            .stop_done
            .as_mut()
            .ok_or("stop receiver")?
            .try_recv()
            .is_err()
    );
    fixture.probe.release();
    tokio::time::timeout(BOUND, fixture.probe.finished()).await?;
    fixture.join_stop().await?;
    assert!(state.upgrade().is_none());
    assert_eq!(fixture.registry.jobs.available_permits(), 128);
    assert!(
        !member
            .room
            .owner
            .lock()
            .map_err(|_| "owner poisoned")?
            .settings
            .visuals()
    );
    Ok(())
}

pub(super) async fn global_budget(fixture: &mut Fixture) -> Result {
    use crate::protocol::{errors::ProtocolError, events::ServerMessage};
    let budget = Arc::clone(&fixture.registry.jobs).try_acquire_many_owned(128)?;
    fixture.command("update_settings", 20).await?;
    assert!(matches!(
        fixture.receive().await?,
        ServerMessage::Error {
            error: ProtocolError::RateLimited {},
            ..
        }
    ));
    assert!(
        fixture
            .owner
            .as_ref()
            .ok_or("owner")?
            .lock()?
            .settings_jobs
            .is_empty()
    );
    drop(budget);
    fixture.command("request_snapshot", 21).await?;
    assert!(
        matches!(fixture.receive().await?, ServerMessage::RoomSnapshot { snapshot, .. } if snapshot.revision.0.value() == 0)
    );
    super::settings_wire_races::accepted(fixture.receive().await?, 21, 0);
    Ok(())
}

pub(super) async fn capacity(fixture: &Fixture) -> Result {
    use crate::{
        auth::{RequestPolicy, TransportSecurity},
        protocol::{dto::ClientMessage, errors::ProtocolError},
        ws::{
            admission::{AdmissionContext, CreateRoom},
            codec,
            delivery::Delivery,
            handler::WsState,
            settings::{RoomSettings, RoomSettingsInput},
        },
    };
    use serde_json::json;
    let state = WsState::with_rooms(
        fixture.service.clone(),
        RequestPolicy::new("https://poker.example", TransportSecurity::Https)?,
    );
    let mut sinks = Vec::new();
    for index in 0..128_u32 {
        let member = if index == 0 {
            fixture.registry.member(
                &fixture.auth.authenticate(fixture.token.clone()).await?,
                fixture.room,
            )?
        } else {
            let address = std::net::IpAddr::V4(std::net::Ipv4Addr::from(index + 1000));
            let token = super::settings_wire_fixture::guest_at(&fixture.auth, address).await?;
            let settings = RoomSettings::parse(RoomSettingsInput::defaults("capacity")?)?;
            fixture
                .service
                .create(
                    AdmissionContext { token, address },
                    CreateRoom {
                        hidden: false,
                        settings,
                        password: None,
                    },
                )
                .await?
                .admission
                .handle
        };
        let sink = Arc::new(Delivery::new(member.session.clone()));
        let message: ClientMessage = serde_json::from_value(
            json!({"type":"update_settings","protocolVersion":1,
            "commandId":uuid::Uuid::from_u128(u128::from(index) + 1).to_string(),"roomId":member.identity().room_id.to_string(),
            "incarnationId":member.identity().incarnation_id.to_string(),"settings":super::settings_wire_fixture::settings()}),
        )?;
        codec::dispatch(message, &state, &sink)?;
        sinks.push(sink);
    }
    fixture.entered().await?;
    assert_eq!(fixture.registry.jobs.available_permits(), 0);
    assert_eq!(
        fixture
            .owner
            .as_ref()
            .ok_or("owner")?
            .lock()?
            .settings_jobs
            .len(),
        128
    );
    let message = serde_json::from_value(json!({"type":"update_settings","protocolVersion":1,
        "commandId":uuid::Uuid::from_u128(129).to_string(),"roomId":fixture.room.room_id.to_string(),
        "incarnationId":fixture.room.incarnation_id.to_string(),"settings":super::settings_wire_fixture::settings()}))?;
    assert!(matches!(
        codec::dispatch(message, &state, sinks.first().ok_or("first sink")?),
        Err(ProtocolError::RateLimited {})
    ));
    assert_eq!(
        fixture
            .owner
            .as_ref()
            .ok_or("owner")?
            .lock()?
            .settings_jobs
            .len(),
        128
    );
    Ok(())
}

pub(super) async fn queued(fixture: &mut Fixture) -> Result {
    use crate::protocol::{
        errors::ProtocolError,
        events::{CommandStatus, ServerMessage},
    };
    fixture.entered().await?;
    fixture.command("close", 21).await?;
    fixture.command("update_settings", 20).await?;
    tokio::time::timeout(BOUND, fixture.probe.registered()).await?;
    fixture.probe.release();
    super::settings_wire_races::accepted(fixture.receive().await?, 21, 1);
    assert!(
        matches!(fixture.receive().await?, ServerMessage::CommandResult { command_id, revision,
        status: CommandStatus::Rejected { error: ProtocolError::RoomUnavailable {} }, .. }
        if *command_id.0.as_uuid() == uuid::Uuid::from_u128(20) && revision.0.value() == 1)
    );
    assert!(
        matches!(fixture.receive().await?, ServerMessage::RoomClosed { revision, .. } if revision.0.value() == 1)
    );
    tokio::time::timeout(BOUND, fixture.probe.finished()).await?;
    assert!(
        !fixture
            .probe
            .started
            .load(std::sync::atomic::Ordering::Acquire)
    );
    assert_eq!(fixture.registry.jobs.available_permits(), 128);
    Ok(())
}
