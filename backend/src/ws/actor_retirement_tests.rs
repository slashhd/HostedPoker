use super::{Fixture, TestResult, command, request, sink};
use crate::{
    protocol::events::{CommandStatus, ServerMessage},
    ws::{
        commands::Message,
        ingress::MemberIngress,
        transport::{Operation, WireRequest},
    },
};
use futures_util::FutureExt;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;

#[path = "actor_retirement_bounds_tests.rs"]
mod bounds;
#[path = "actor_retirement_rebind_tests.rs"]
mod rebind;

pub(super) fn cleanup(
    fixture: Fixture,
    result: std::thread::Result<TestResult>,
) -> impl std::future::Future<Output = TestResult> + Send {
    let result = result.map(|result| result.map_err(|error| error.to_string()));
    async move {
        let closed = fixture.close().await;
        match result {
            Ok(result) => {
                closed?;
                result?;
                Ok(())
            }
            Err(panic) => {
                drop(closed);
                std::panic::resume_unwind(panic)
            }
        }
    }
}

async fn depart(
    fixture: &mut Fixture,
    handle: &crate::ws::mailbox::ActorHandle<super::fake::FakeGame>,
) -> Result<crate::ws::commands::DepartureReceipt, Box<dyn std::error::Error>> {
    let member = fixture.member.clone();
    let mut departure = std::pin::pin!(handle.depart_between_hands(&member));
    std::future::poll_fn(|cx| {
        assert!(std::future::Future::poll(departure.as_mut(), cx).is_pending());
        std::task::Poll::Ready(())
    })
    .await;
    while let Ok(message) = fixture.actor.inbox.try_recv() {
        fixture.actor.dispatch(message)?;
    }
    Ok(departure.await?)
}

#[tokio::test]
async fn native_departure_preserves_nonsubscriber_settings_and_second_socket_replies() -> TestResult
{
    let (mut fixture, service, handle) = Fixture::with_service().await?;
    let result = AssertUnwindSafe(async {
    let requester = sink(&fixture.member);
    let second = sink(&fixture.member);
    let ingress = MemberIngress::new(fixture.member.clone())?;
    let (registration, sender) = request(&fixture.member, &requester)?;
    ingress.submit(&requester, || handle.begin_wire_settings(registration))?;
    let begin = fixture.actor.inbox.try_recv()?;
    fixture.actor.dispatch(begin)?;
    let other = super::super::departure_tests::admission(&fixture, &service).await?;
    fixture.actor.admit_member(&other)?;
    ingress.submit(&second, || handle.send(Message::Wire(WireRequest {
        command: command(31),
        session: second.session.clone(),
        operation: Operation::Snapshot,
        delivery: Arc::clone(&second),
    })))?;
    let ordinary = fixture.actor.inbox.try_recv()?;
    fixture.actor.dispatch(ordinary)?;
    let before = fixture.actor.revision;
    assert!(fixture.actor.subscribers.is_empty());
    assert_eq!(depart(&mut fixture, &handle).await?.revision, before.checked_next()?);

    assert!(fixture.member.seat().is_err());
    assert!(requester.is_open() && second.is_open());
    let response: ServerMessage = serde_json::from_str(&requester.pop().ok_or("settings rejection lost")?)?;
    assert!(matches!(response, ServerMessage::CommandResult {
        command_id, revision, status: CommandStatus::Rejected { .. }, ..
    } if command_id == command(20) && revision.0 == before));
    let response: ServerMessage = serde_json::from_str(&second.pop().ok_or("ordinary reply lost")?)?;
    assert!(matches!(response, ServerMessage::CommandResult { command_id, .. } if command_id == command(31)));
    assert!(requester.pop().is_none() && second.pop().is_none());
    drop((sender, other));
    Ok(())
    }).catch_unwind().await;
    cleanup(fixture, result).await
}

#[tokio::test]
async fn queued_settings_registrations_finish_before_native_removal() -> TestResult {
    let (mut fixture, service, handle) = Fixture::with_service().await?;
    let result = AssertUnwindSafe(async {
        let other = super::super::departure_tests::admission(&fixture, &service).await?;
        fixture.actor.admit_member(&other)?;
        let delivery = sink(&fixture.member);
        let ingress = MemberIngress::new(fixture.member.clone())?;
        for id in [20, 21] {
            let (mut registration, sender) = request(&fixture.member, &delivery)?;
            registration.reply.disarm();
            registration.reply = crate::ws::wire_settings::SettingsReply::new(
                command(id),
                &fixture.member,
                &delivery,
            );
            ingress.submit(&delivery, || handle.begin_wire_settings(registration))?;
            drop(sender);
        }
        let revision = fixture.actor.revision;

        depart(&mut fixture, &handle).await?;

        for id in [20, 21] {
            let message: ServerMessage =
                serde_json::from_str(&delivery.pop().ok_or("queued rejection")?)?;
            assert!(matches!(message, ServerMessage::CommandResult {
                command_id, revision: actual, status: CommandStatus::Rejected { .. }, ..
            } if command_id == command(id) && actual.0 == revision));
        }
        assert!(delivery.is_open());
        assert!(delivery.pop().is_none());
        drop(other);
        Ok(())
    })
    .catch_unwind()
    .await;
    cleanup(fixture, result).await
}

#[tokio::test]
async fn rejected_native_departure_reopens_gate_and_preserves_pending_settings() -> TestResult {
    let (mut fixture, _, handle) = Fixture::with_service().await?;
    let result = AssertUnwindSafe(async {
        let delivery = sink(&fixture.member);
        let ingress = MemberIngress::new(fixture.member.clone())?;
        let (registration, sender) = request(&fixture.member, &delivery)?;
        ingress.submit(&delivery, || handle.begin_wire_settings(registration))?;
        let error = depart(&mut fixture, &handle).await.err().ok_or("orphan rejection")?;
        assert!(matches!(error.downcast_ref::<crate::ws::commands::ActorError>(), Some(crate::ws::commands::ActorError::WouldOrphanRoom)));
        ingress.submit(&delivery, || handle.send(Message::Wire(WireRequest {
            command: command(31), session: delivery.session.clone(), operation: Operation::Snapshot,
            delivery: Arc::clone(&delivery),
        })))?;
        let message = fixture.actor.inbox.try_recv()?;
        fixture.actor.dispatch(message)?;
        assert!(sender.send(Ok(crate::ws::PreparedSettings::new(
            crate::ws::settings::RoomSettings::parse(crate::ws::settings::RoomSettingsInput::defaults("After rejection")?)?,
            super::fake::FakeGame::new,
        ))).is_ok());
        let completion = fixture.actor.wire_settings.wait().await;
        fixture.actor.complete_wire_settings(completion)?;
        let ordinary: ServerMessage = serde_json::from_str(&delivery.pop().ok_or("ordinary result")?)?;
        assert!(matches!(ordinary, ServerMessage::CommandResult { command_id, .. } if command_id == command(31)));
        let settings: ServerMessage = serde_json::from_str(&delivery.pop().ok_or("settings result")?)?;
        assert!(matches!(settings, ServerMessage::CommandResult { command_id, revision, status: CommandStatus::Accepted {}, .. }
            if command_id == command(20) && revision.0.value() == 1));
        assert_eq!(fixture.member.settings()?.name(), "After rejection");
        assert!(delivery.is_open());
        assert!(delivery.pop().is_none());
        Ok(())
    }).catch_unwind().await;
    cleanup(fixture, result).await
}
