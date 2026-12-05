use super::{Fixture, TestResult, cleanup, command, depart, request, sink};
use crate::{
    protocol::{
        dto::counts::V1,
        events::{CommandStatus, ServerMessage},
    },
    ws::{
        commands::Message,
        ingress::MemberIngress,
        outbound::CAPACITY,
        transport::{Operation, WireRequest},
    },
};
use futures_util::FutureExt;
use std::{panic::AssertUnwindSafe, sync::Arc};

#[tokio::test]
async fn retirement_overflow_closes_only_full_socket_and_keeps_other_fifo() -> TestResult {
    let (mut fixture, service, handle) = Fixture::with_service().await?;
    let result = AssertUnwindSafe(async {
        let full = sink(&fixture.member);
        let healthy = sink(&fixture.member);
        let (registration, sender) = request(&fixture.member, &full)?;
        fixture.actor.begin_wire_settings(registration);
        let other = super::super::super::departure_tests::admission(&fixture, &service).await?;
        fixture.actor.admit_member(&other)?;
        let frame = ServerMessage::CommandResult {
            protocol_version: V1, command_id: command(40), revision: fixture.actor.revision.into(),
            status: CommandStatus::Accepted {},
        };
        for _ in 0..CAPACITY { full.push(&frame); }
        assert!(full.is_open());
        fixture.actor.wire(WireRequest {
            command: command(41), session: healthy.session.clone(), operation: Operation::Snapshot,
            delivery: Arc::clone(&healthy),
        });

        depart(&mut fixture, &handle).await?;

        assert!(!full.is_open());
        assert!(full.pop().is_none());
        let result: ServerMessage = serde_json::from_str(&healthy.pop().ok_or("healthy reply")?)?;
        assert!(matches!(result, ServerMessage::CommandResult { command_id, .. } if command_id == command(41)));
        assert!(healthy.is_open());
        assert!(healthy.pop().is_none());
        drop((sender, other));
        Ok(())
    }).catch_unwind().await;
    cleanup(fixture, result).await
}

#[tokio::test]
async fn revoked_session_cannot_drain_member_retirement() -> TestResult {
    let (mut fixture, service, handle) = Fixture::with_service().await?;
    let delivery = sink(&fixture.member);
    let result = AssertUnwindSafe(async {
        let (registration, sender) = request(&fixture.member, &delivery)?;
        fixture.actor.begin_wire_settings(registration);
        let other = super::super::super::departure_tests::admission(&fixture, &service).await?;
        fixture.actor.admit_member(&other)?;
        depart(&mut fixture, &handle).await?;
        assert!(delivery.is_open());
        drop((sender, other));
        Ok(())
    })
    .catch_unwind()
    .await;
    cleanup(fixture, result).await?;
    assert!(!delivery.is_open());
    assert!(delivery.pop().is_none());
    Ok(())
}

#[tokio::test]
async fn delivery_tracking_is_bounded_and_reclaims_closed_sockets() -> TestResult {
    let (mut fixture, _, handle) = Fixture::with_service().await?;
    let result = AssertUnwindSafe(async {
        let ingress = MemberIngress::new(fixture.member.clone())?;
        let mut deliveries = Vec::new();
        for _ in 0..=512 {
            let delivery = sink(&fixture.member);
            ingress.submit(&delivery, || handle.send(Message::Wire(WireRequest {
                command: command(50), session: delivery.session.clone(), operation: Operation::Snapshot,
                delivery: Arc::clone(&delivery),
            })))?;
            let message = fixture.actor.inbox.try_recv()?;
            fixture.actor.dispatch(message)?;
            deliveries.push(delivery);
        }
        assert!(deliveries.iter().take(512).all(|sink| sink.is_open()));
        assert!(!deliveries.last().ok_or("overflow")?.is_open());
        deliveries.first().ok_or("first")?.close();
        let replacement = sink(&fixture.member);
        fixture.actor.wire(WireRequest {
            command: command(51), session: replacement.session.clone(), operation: Operation::Snapshot,
            delivery: Arc::clone(&replacement),
        });
        assert!(replacement.is_open());
        assert!(matches!(serde_json::from_str::<ServerMessage>(&replacement.pop().ok_or("replacement result")?)?,
            ServerMessage::CommandResult { command_id, .. } if command_id == command(51)));
        Ok(())
    }).catch_unwind().await;
    cleanup(fixture, result).await
}

#[tokio::test]
async fn failed_enqueue_does_not_grant_retired_delivery_authority() -> TestResult {
    let (mut fixture, service, handle) = Fixture::with_service().await?;
    let result = AssertUnwindSafe(async {
        let other = super::super::super::departure_tests::admission(&fixture, &service).await?;
        fixture.actor.admit_member(&other)?;
        for _ in 0..256 {
            let (reply, _) = tokio::sync::oneshot::channel();
            handle.send(Message::Snapshot(fixture.member.session.clone(), reply))?;
        }
        let delivery = sink(&fixture.member);
        let ingress = MemberIngress::new(fixture.member.clone())?;
        let (registration, sender) = request(&fixture.member, &delivery)?;
        assert!(matches!(
            ingress.submit(&delivery, || handle.begin_wire_settings(registration)),
            Err(crate::ws::commands::ActorError::Busy)
        ));
        while let Ok(message) = fixture.actor.inbox.try_recv() {
            fixture.actor.dispatch(message)?;
        }

        depart(&mut fixture, &handle).await?;

        assert!(delivery.pop().is_none());
        assert!(!delivery.is_open());
        drop((sender, other));
        Ok(())
    })
    .catch_unwind()
    .await;
    cleanup(fixture, result).await
}
