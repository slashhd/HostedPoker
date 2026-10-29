use super::super::Fixture;
use crate::ws::{delivery::Delivery, wire_settings::PreparationControl};
use crate::{
    engine::money::Revision,
    protocol::{dto::counts::V1, events::ServerMessage},
    ws::RoomIdentity,
};
use std::sync::Arc;

#[test]
fn cancellation_wakes_gate_when_proceed_already_fills_capacity() {
    let (control, runtime, gate) = PreparationControl::worker();
    control.proceed();
    drop(control);
    assert!(!gate.wait());
    drop(runtime);
}

#[test]
fn runtime_cancellation_wakes_gate_while_actor_control_is_retained() {
    let (control, runtime, gate) = PreparationControl::worker();
    runtime.cancel();
    assert!(!gate.wait());
    drop(control);
}

#[tokio::test]
async fn stale_result_and_fatal_cleanup_never_touch_different_active_binding()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = Fixture::new().await?;
    let sink = Arc::new(Delivery::new(fixture.member.session.clone()));
    assert!(sink.bind(fixture.member.clone()));
    let different = RoomIdentity {
        incarnation_id: uuid::Uuid::from_u128(123),
        ..fixture.member.identity()
    };
    sink.settings_result(
        different,
        &ServerMessage::RoomClosed {
            protocol_version: V1,
            room_id: different.room_id.into(),
            incarnation_id: different.incarnation_id.into(),
            revision: Revision::new(0).into(),
        },
    );
    sink.close_settings_binding(different);
    assert!(sink.is_open());
    assert!(sink.pop().is_none());
    fixture.close().await
}

#[tokio::test]
async fn full_mailbox_disarms_unadmitted_reply_and_cancels_worker_gate() -> super::super::TestResult
{
    use crate::ws::commands::{ActorError, Message};
    let (fixture, _, handle) = Fixture::with_service().await?;
    let sink = super::sink(&fixture.member);
    for _ in 0..256 {
        let (reply, receiver) = tokio::sync::oneshot::channel();
        handle.send(Message::Snapshot(fixture.member.session.clone(), reply))?;
        drop(receiver);
    }
    let (mut request, sender) = super::request(&fixture.member, &sink)?;
    let (control, runtime, gate) = PreparationControl::worker();
    request.control = control;
    assert!(matches!(
        handle.begin_wire_settings(request),
        Err(ActorError::Busy)
    ));
    assert!(sink.is_open());
    assert!(!gate.wait());
    assert!(sender.is_closed());
    drop(runtime);
    fixture.close().await
}

#[tokio::test]
async fn first_hand_guard_wins_over_prepared_failure_after_begin() -> super::super::TestResult {
    use crate::{
        engine::ids::HandId,
        protocol::{errors::ProtocolError, events::CommandStatus},
        ws::wire_settings::SettingsPreparationError,
    };
    let mut fixture = Fixture::new().await?;
    let sink = super::sink(&fixture.member);
    let (request, sender) = super::request(&fixture.member, &sink)?;
    fixture.actor.begin_wire_settings(request);
    fixture.actor.hand = Some(HandId::from_uuid(uuid::Uuid::nil()));
    assert!(
        sender
            .send(Err(SettingsPreparationError::InvalidSettings))
            .is_ok()
    );
    let completion = fixture.actor.wire_settings.wait().await;
    fixture.actor.complete_wire_settings(completion)?;
    assert!(matches!(
        super::result(&sink)?,
        (
            0,
            CommandStatus::Rejected {
                error: ProtocolError::IllegalAction {}
            }
        )
    ));
    fixture.close().await
}

#[tokio::test]
async fn final_factory_failure_rejects_once_without_partial_grant_swap() -> super::super::TestResult
{
    use crate::{
        protocol::{errors::ProtocolError, events::CommandStatus},
        ws::{
            PreparedSettings,
            commands::ActorError,
            settings::{RoomSettings, RoomSettingsInput},
        },
    };
    let mut fixture = Fixture::new().await?;
    let sink = super::sink(&fixture.member);
    let (request, sender) = super::request(&fixture.member, &sink)?;
    fixture.actor.begin_wire_settings(request);
    let settings = RoomSettings::parse(RoomSettingsInput::defaults("Rejected factory")?)?;
    assert!(
        sender
            .send(Ok(PreparedSettings::new(settings, |_, _| Err(
                ActorError::Invariant
            ))))
            .is_ok()
    );
    let completion = fixture.actor.wire_settings.wait().await;
    fixture.actor.complete_wire_settings(completion)?;
    assert!(matches!(
        super::result(&sink)?,
        (
            0,
            CommandStatus::Rejected {
                error: ProtocolError::Internal {}
            }
        )
    ));
    assert_eq!(fixture.member.settings()?.name(), "Unit");
    assert_eq!(fixture.member.seat()?.stack.value(), 2000);
    assert!(sink.pop().is_none());
    fixture.close().await
}

#[derive(Debug)]
struct AuthClock(std::sync::atomic::AtomicU64);
impl crate::auth::Clock for AuthClock {
    fn now(&self) -> Result<crate::auth::Timestamp, crate::auth::AuthError> {
        crate::auth::Timestamp::new(self.0.load(std::sync::atomic::Ordering::SeqCst))
    }
}

#[tokio::test]
async fn expired_pending_session_cannot_apply_or_drain_a_prepared_result()
-> super::super::TestResult {
    use crate::ws::wire_settings::SettingsPreparationError;
    let clock = Arc::new(AuthClock(std::sync::atomic::AtomicU64::new(10)));
    let (mut fixture, _, _) = Fixture::with_clock(clock.clone()).await?;
    let sink = super::sink(&fixture.member);
    let (request, sender) = super::request(&fixture.member, &sink)?;
    fixture.actor.begin_wire_settings(request);
    clock.0.store(86_410, std::sync::atomic::Ordering::SeqCst);
    assert!(
        sender
            .send(Err(SettingsPreparationError::InvalidSettings))
            .is_ok()
    );
    let completion = fixture.actor.wire_settings.wait().await;
    fixture.actor.complete_wire_settings(completion)?;
    assert_eq!(fixture.actor.settings.name(), "Unit");
    assert_eq!(fixture.actor.revision.value(), 0);
    assert!(!sink.is_open());
    assert!(sink.pop().is_none());
    fixture.close().await
}

#[tokio::test]
async fn unrelated_settlement_completion_preserves_the_registered_settings_receiver()
-> super::super::TestResult {
    use crate::{
        protocol::{errors::ProtocolError, events::CommandStatus},
        ws::wire_settings::SettingsPreparationError,
    };
    let mut fixture = Fixture::new().await?;
    let sink = super::sink(&fixture.member);
    let (request, sender) = super::request(&fixture.member, &sink)?;
    fixture.actor.begin_wire_settings(request);
    fixture.start()?;
    fixture.finish()?;
    let request = fixture.settlements.try_recv()?;
    let identity = request.outcome().identity();
    assert!(request.acknowledge(identity));
    fixture.drive_settlement().await?;
    let revision = fixture.actor.revision.value();
    assert!(
        sender
            .send(Err(SettingsPreparationError::InvalidSettings))
            .is_ok()
    );
    let completion = fixture.actor.wire_settings.wait().await;
    fixture.actor.complete_wire_settings(completion)?;
    assert!(
        matches!(super::result(&sink)?, (actual, CommandStatus::Rejected { error: ProtocolError::IllegalAction {} }) if actual == revision)
    );
    assert!(sink.pop().is_none());
    fixture.close().await
}
