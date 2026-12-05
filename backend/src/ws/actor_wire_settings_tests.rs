use super::{Fixture, TestResult, fake};
use crate::{
    engine::money::Revision,
    protocol::{
        dto::scalars::CommandId,
        errors::ProtocolError,
        events::{CommandStatus, ServerMessage},
    },
    ws::{
        PreparedSettings, RoomHandle,
        delivery::Delivery,
        settings::{RoomSettings, RoomSettingsInput},
        transport::{Operation, WireRequest},
        wire_settings::{
            BeginWireSettings, PreparationControl, PreparedSettingsResult,
            SettingsPreparationError, SettingsReply, WireSettingsJobLease, WireSettingsPending,
        },
    },
};
use std::sync::Arc;
use tokio::sync::{Semaphore, oneshot};

#[path = "wire_settings_tests.rs"]
mod ownership_tests;

#[path = "ingress_tests.rs"]
mod ingress_tests;

#[path = "actor_leave_tests.rs"]
mod leave_tests;
#[path = "actor_retirement_tests.rs"]
mod retirement_tests;

fn command(value: u128) -> CommandId {
    CommandId(crate::engine::ids::CommandId::from_uuid(
        uuid::Uuid::from_u128(value),
    ))
}

type Preparation = (
    BeginWireSettings<fake::FakeGame>,
    oneshot::Sender<PreparedSettingsResult<fake::FakeGame>>,
);

fn request(
    member: &RoomHandle,
    sink: &Arc<Delivery>,
) -> Result<Preparation, Box<dyn std::error::Error>> {
    let (sender, receiver) = oneshot::channel();
    let lease = Arc::new(WireSettingsJobLease::new(
        Arc::new(Semaphore::new(128)),
        (
            Arc::new(Semaphore::new(1)).try_acquire_owned()?,
            Arc::new(Semaphore::new(128)).try_acquire_owned()?,
        ),
    ));
    Ok((
        BeginWireSettings {
            reply: SettingsReply::new(command(20), member, sink),
            receiver,
            control: PreparationControl::Immediate,
            lease,
        },
        sender,
    ))
}

fn sink(member: &RoomHandle) -> Arc<Delivery> {
    let sink = Arc::new(Delivery::new(member.session.clone()));
    assert!(sink.bind(member.clone()));
    sink
}

fn result(sink: &Delivery) -> Result<(u64, CommandStatus), Box<dyn std::error::Error>> {
    match serde_json::from_str(&sink.pop().ok_or("result missing")?)? {
        ServerMessage::CommandResult {
            command_id,
            revision,
            status,
            ..
        } => {
            assert_eq!(command_id, command(20));
            Ok((revision.0.value(), status))
        }
        other => Err(format!("expected command result: {other:?}").into()),
    }
}

#[tokio::test]
async fn borrowed_receiver_survives_losing_selection_and_consumes_exact_completion() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let sink = sink(&fixture.member);
    let (request, sender) = request(&fixture.member, &sink)?;
    fixture.actor.begin_wire_settings(request);
    std::future::poll_fn(|cx| {
        let mut wait = std::pin::pin!(fixture.actor.wire_settings.wait());
        assert!(std::future::Future::poll(wait.as_mut(), cx).is_pending());
        std::task::Poll::Ready(())
    })
    .await;
    fixture.actor.snapshot(&fixture.member.session)?;
    let settings = RoomSettings::parse(RoomSettingsInput::defaults("Applied")?)?;
    assert!(
        sender
            .send(Ok(PreparedSettings::new(settings, fake::FakeGame::new)))
            .is_ok()
    );
    let completion = fixture.actor.wire_settings.wait().await;
    fixture.actor.complete_wire_settings(completion)?;
    assert!(matches!(result(&sink)?, (1, CommandStatus::Accepted {})));
    assert!(matches!(
        fixture.actor.wire_settings,
        WireSettingsPending::Idle
    ));
    assert!(sink.pop().is_none());
    fixture.close().await
}

#[tokio::test]
async fn current_admin_authorization_precedes_stale_preparation_failure() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let sink = sink(&fixture.member);
    let (request, sender) = request(&fixture.member, &sink)?;
    fixture.actor.begin_wire_settings(request);
    fixture
        .actor
        .members
        .values_mut()
        .next()
        .ok_or("member")?
        .admin = false;
    fixture.actor.revision = Revision::new(7);
    assert!(
        sender
            .send(Err(SettingsPreparationError::InvalidSettings))
            .is_ok()
    );
    let completion = fixture.actor.wire_settings.wait().await;
    fixture.actor.complete_wire_settings(completion)?;
    assert!(matches!(
        result(&sink)?,
        (
            7,
            CommandStatus::Rejected {
                error: ProtocolError::Forbidden {}
            }
        )
    ));
    assert_eq!(fixture.actor.settings.name(), "Unit");
    fixture.close().await
}

#[tokio::test]
async fn lost_sender_is_one_correlated_internal_at_current_revision() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let sink = sink(&fixture.member);
    let (request, sender) = request(&fixture.member, &sink)?;
    fixture.actor.begin_wire_settings(request);
    drop(sender);
    let completion = fixture.actor.wire_settings.wait().await;
    fixture.actor.complete_wire_settings(completion)?;
    assert!(matches!(
        result(&sink)?,
        (
            0,
            CommandStatus::Rejected {
                error: ProtocolError::Internal {}
            }
        )
    ));
    assert!(sink.pop().is_none());
    fixture.close().await
}

#[tokio::test]
async fn active_close_rejects_original_id_before_terminal_without_preparation() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let sink = sink(&fixture.member);
    let (request, sender) = request(&fixture.member, &sink)?;
    fixture.actor.begin_wire_settings(request);
    fixture.actor.wire(WireRequest {
        command: command(21),
        session: fixture.member.session.clone(),
        operation: Operation::Close,
        delivery: Arc::clone(&sink),
    });
    assert!(fixture.actor.finalize_close()?);
    let close: ServerMessage = serde_json::from_str(&sink.pop().ok_or("close ACK")?)?;
    assert!(
        matches!(close, ServerMessage::CommandResult { command_id, revision, status: CommandStatus::Accepted {}, .. }
        if command_id == command(21) && revision.0.value() == 1)
    );
    assert!(matches!(
        result(&sink)?,
        (
            1,
            CommandStatus::Rejected {
                error: ProtocolError::RoomUnavailable {}
            }
        )
    ));
    assert!(
        matches!(serde_json::from_str::<ServerMessage>(&sink.pop().ok_or("terminal")?)?, ServerMessage::RoomClosed { revision, .. } if revision.0.value() == 1)
    );
    assert!(sender.send(Err(SettingsPreparationError::Busy)).is_err());
    assert!(sink.pop().is_none());
    fixture.close().await
}

#[tokio::test]
async fn queued_begin_is_drained_without_proceed_before_close_terminal() -> TestResult {
    let (mut fixture, _, handle) = Fixture::with_service().await?;
    let sink = sink(&fixture.member);
    let (mut request, sender) = request(&fixture.member, &sink)?;
    let (control, runtime_control, gate) = PreparationControl::worker();
    request.control = control;
    let lease = Arc::downgrade(&request.lease);
    handle.begin_wire_settings(request)?;
    fixture.actor.wire(WireRequest {
        command: command(21),
        session: fixture.member.session.clone(),
        operation: Operation::Close,
        delivery: Arc::clone(&sink),
    });
    assert!(fixture.actor.finalize_close()?);
    assert!(!gate.wait());
    assert!(lease.upgrade().is_none());
    assert!(sender.send(Err(SettingsPreparationError::Busy)).is_err());
    assert!(sink.pop().is_some());
    assert!(matches!(
        result(&sink)?,
        (
            1,
            CommandStatus::Rejected {
                error: ProtocolError::RoomUnavailable {}
            }
        )
    ));
    assert!(sink.pop().is_some());
    assert!(sink.pop().is_none());
    drop(runtime_control);
    fixture.close().await
}

#[tokio::test]
async fn actor_destruction_fail_closes_armed_pending_reply() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let sink = sink(&fixture.member);
    let (request, sender) = request(&fixture.member, &sink)?;
    fixture.actor.begin_wire_settings(request);
    fixture.close().await?;
    assert!(!sink.is_open());
    assert!(
        sender
            .send(Err(SettingsPreparationError::Internal))
            .is_err()
    );
    Ok(())
}
