use super::retirement_tests::cleanup;
use super::{Fixture, TestResult, command, fake, request, sink};
use crate::{
    protocol::events::{CommandStatus, ServerMessage},
    ws::{
        commands::{ActorError, Message, SystemCommand},
        ingress::MemberIngress,
        mailbox::ActorHandle,
        transport::{Operation, WireRequest},
    },
};
use futures_util::FutureExt;
use std::{panic::AssertUnwindSafe, sync::Arc, time::Duration};

#[path = "actor_leave_delivery_tests.rs"]
mod delivery;
#[path = "actor_empty_tests.rs"]
mod empty;
#[path = "actor_leave_settlement_tests.rs"]
mod settlement;

fn enqueue(
    handle: &ActorHandle<fake::FakeGame>,
    member: &crate::ws::RoomHandle,
    delivery: &Arc<crate::ws::delivery::Delivery>,
) -> Result<(), ActorError> {
    MemberIngress::new(member.clone())?.seal_wire(delivery, |seal| {
        handle.send(Message::Wire(WireRequest {
            command: command(60),
            session: member.session.clone(),
            operation: Operation::LeaveRoom(seal),
            delivery: Arc::clone(delivery),
        }))
    })
}

fn drain(fixture: &mut Fixture) -> Result<(), ActorError> {
    while let Ok(message) = fixture.actor.inbox.try_recv() {
        fixture.actor.dispatch(message)?;
    }
    Ok(())
}

fn accepted(delivery: &crate::ws::delivery::Delivery) -> TestResult {
    let message: ServerMessage = serde_json::from_str(&delivery.pop().ok_or("leave ACK")?)?;
    assert!(
        matches!(message, ServerMessage::CommandResult { command_id, status: CommandStatus::Accepted {}, .. }
        if command_id == command(60))
    );
    Ok(())
}

#[tokio::test]
async fn leave_preserves_noncurrent_turn_at_29_and_processes_overdue_timeout_first() -> TestResult {
    for seconds in [29, 30] {
        let (mut f, service, handle) = Fixture::with_service().await?;
        let result = AssertUnwindSafe(async {
            let first = super::super::departure_tests::admission(&f, &service).await?;
            let second = super::super::departure_tests::admission(&f, &service).await?;
            f.actor.admit_member(&first)?;
            f.actor.admit_member(&second)?;
            tokio::time::pause();
            f.start()?;
            let turn = f.actor.turn.ok_or("turn")?;
            let session = [&f.member.session, &first.session, &second.session]
                .into_iter()
                .find(|session| session.principal().player_id() != turn.player)
                .ok_or("leaver")?
                .clone();
            let member = crate::ws::RoomHandle {
                room: Arc::clone(&f.actor.room),
                session,
            };
            let delivery = sink(&member);
            tokio::time::advance(Duration::from_secs(seconds)).await;

            enqueue(&handle, &member, &delivery)?;
            drain(&mut f)?;

            accepted(&delivery)?;
            let after = f.actor.turn.ok_or("preserved turn")?;
            assert_eq!(after.player, turn.player);
            if seconds == 29 {
                assert_eq!(after, turn);
                tokio::time::advance(Duration::from_secs(1)).await;
                f.actor.system(SystemCommand::Timeout(turn))?;
                assert_ne!(f.actor.turn, Some(turn));
            } else {
                assert_ne!(after.id, turn.id);
                assert_eq!(after.generation, turn.generation + 1);
                assert_eq!(after.deadline, turn.deadline + Duration::from_secs(30));
            }
            assert_eq!(
                f.actor.snapshot(&first.session).err().is_some(),
                first.session.principal() == member.session.principal()
            );
            tokio::time::resume();
            drop((first, second));
            Ok(())
        })
        .catch_unwind()
        .await;
        cleanup(f, result).await?;
    }
    Ok(())
}

#[tokio::test]
async fn rejected_leave_reopens_exact_gate_without_cancelling_admitted_settings() -> TestResult {
    let (mut f, _, handle) = Fixture::with_service().await?;
    let result = AssertUnwindSafe(async {
        let delivery = sink(&f.member);
        let ingress = MemberIngress::new(f.member.clone())?;
        let (registration, sender) = request(&f.member, &delivery)?;
        ingress.submit(&delivery, || handle.begin_wire_settings(registration))?;
        enqueue(&handle, &f.member, &delivery)?;
        assert!(matches!(ingress.submit(&delivery, || Ok(())), Err(ActorError::Forbidden)));

        f.actor.revision = crate::engine::money::Revision::new(u64::MAX);
        drain(&mut f)?;

        let message: ServerMessage = serde_json::from_str(&delivery.pop().ok_or("rejection")?)?;
        assert!(matches!(message, ServerMessage::CommandResult { command_id, status: CommandStatus::Rejected { .. }, .. }
            if command_id == command(60)));
        ingress.submit(&delivery, || Ok(()))?;
        f.actor.revision = crate::engine::money::Revision::new(0);
        assert!(sender.send(Ok(crate::ws::PreparedSettings::new(
            crate::ws::settings::RoomSettings::parse(crate::ws::settings::RoomSettingsInput::defaults("After leave rejection")?)?,
            fake::FakeGame::new,
        ))).is_ok());
        let completion = f.actor.wire_settings.wait().await;
        f.actor.complete_wire_settings(completion)?;
        assert!(matches!(serde_json::from_str::<ServerMessage>(&delivery.pop().ok_or("settings result")?)?,
            ServerMessage::CommandResult { command_id, status: CommandStatus::Accepted {}, .. } if command_id == command(20)));
        assert!(delivery.is_open());
        Ok(())
    }).catch_unwind().await;
    cleanup(f, result).await
}

#[tokio::test]
async fn saturated_leave_enqueue_does_not_seal_membership() -> TestResult {
    let (f, _, handle) = Fixture::with_service().await?;
    let result = AssertUnwindSafe(async {
        for _ in 0..256 {
            let (reply, _) = tokio::sync::oneshot::channel();
            handle.send(Message::Snapshot(f.member.session.clone(), reply))?;
        }
        let delivery = sink(&f.member);
        assert!(matches!(
            enqueue(&handle, &f.member, &delivery),
            Err(ActorError::Busy)
        ));
        MemberIngress::new(f.member.clone())?.submit(&delivery, || Ok(()))?;
        Ok(())
    })
    .catch_unwind()
    .await;
    cleanup(f, result).await
}
