use super::{Fixture, TestResult, command, request, sink};
use crate::ws::{
    commands::{ActorError, DepartureRequest, Message},
    delivery::Delivery,
    ingress::MemberIngress,
    transport::{Operation, WireRequest},
};
use std::{
    sync::{Arc, mpsc},
    time::Duration,
};
use tokio::sync::oneshot;

#[path = "ingress_lock_tests.rs"]
mod lock_tests;
#[path = "ingress_seal_tests.rs"]
mod seal_tests;

#[tokio::test]
async fn rejected_orphan_departure_reopens_admission() -> TestResult {
    let (mut fixture, _, handle) = Fixture::with_service().await?;
    let ingress = MemberIngress::new(fixture.member.clone())?;
    let (reply, receiver) = oneshot::channel();
    ingress.seal(|seal| {
        handle.send(Message::Depart(DepartureRequest {
            session: fixture.member.session.clone(),
            seal: Some(seal),
            reply,
        }))
    })?;
    let marker = fixture.actor.inbox.try_recv()?;

    fixture.actor.dispatch(marker)?;

    assert!(matches!(receiver.await?, Err(ActorError::WouldOrphanRoom)));
    let second_socket = Delivery::new(fixture.member.session.clone());
    ingress.submit(&second_socket, || Ok(()))?;
    fixture.close().await
}

#[tokio::test]
async fn admitted_command_and_settings_are_physically_before_seal_marker() -> TestResult {
    for settings in [false, true] {
        let (mut fixture, _, handle) = Fixture::with_service().await?;
        let ingress = MemberIngress::new(fixture.member.clone())?;
        let delivery = sink(&fixture.member);
        let (begun, admission) = mpsc::sync_channel(0);
        let (resume, resumed) = mpsc::sync_channel(0);
        let (sealing, seal_started) = mpsc::sync_channel(0);
        let (prepared, sender) = request(&fixture.member, &delivery)?;
        let (reply, receiver) = oneshot::channel();

        std::thread::scope(|scope| -> Result<(), ActorError> {
            let submit_ingress = &ingress;
            let submit_delivery = &delivery;
            let submit_handle = &handle;
            let submit = scope.spawn(move || {
                submit_ingress.submit(submit_delivery, || {
                    begun.send(()).map_err(|_| ActorError::Invariant)?;
                    resumed
                        .recv_timeout(Duration::from_secs(5))
                        .map_err(|_| ActorError::Invariant)?;
                    if settings {
                        submit_handle.begin_wire_settings(prepared)
                    } else {
                        submit_handle.send(Message::Wire(WireRequest {
                            command: command(30),
                            session: submit_delivery.session.clone(),
                            operation: Operation::SetSitOut(true),
                            delivery: Arc::clone(submit_delivery),
                        }))
                    }
                })
            });
            admission
                .recv_timeout(Duration::from_secs(5))
                .map_err(|_| ActorError::Invariant)?;
            let seal = scope.spawn(|| {
                sealing.send(()).map_err(|_| ActorError::Invariant)?;
                ingress.seal(|seal| {
                    handle.send(Message::Depart(DepartureRequest {
                        session: fixture.member.session.clone(),
                        seal: Some(seal),
                        reply,
                    }))
                })
            });
            seal_started
                .recv_timeout(Duration::from_secs(5))
                .map_err(|_| ActorError::Invariant)?;
            resume.send(()).map_err(|_| ActorError::Invariant)?;
            submit.join().map_err(|_| ActorError::Invariant)??;
            seal.join().map_err(|_| ActorError::Invariant)??;
            Ok(())
        })?;

        let first = fixture.actor.inbox.try_recv()?;
        if settings {
            let Message::BeginWireSettings(mut registration) = first else {
                return Err("Begin must precede marker".into());
            };
            registration.reply.disarm();
        } else {
            assert!(matches!(first, Message::Wire(_)));
        }
        assert!(matches!(
            fixture.actor.inbox.try_recv()?,
            Message::Depart(_)
        ));
        assert!(fixture.actor.inbox.try_recv().is_err());
        assert!(receiver.await.is_err());
        let second_socket = Delivery::new(fixture.member.session.clone());
        for target in [&*delivery, &second_socket] {
            assert!(matches!(
                ingress.submit(target, || handle.send(Message::Wire(WireRequest {
                    command: command(31),
                    session: delivery.session.clone(),
                    operation: Operation::Start,
                    delivery: Arc::clone(&delivery),
                }))),
                Err(ActorError::Forbidden)
            ));
        }
        assert!(fixture.actor.inbox.try_recv().is_err());
        drop(sender);
        fixture.close().await?;
    }
    Ok(())
}

#[tokio::test]
async fn failed_seal_preserves_open_gate_on_full_and_closed_mailbox() -> TestResult {
    let (mut fixture, _, handle) = Fixture::with_service().await?;
    let ingress = MemberIngress::new(fixture.member.clone())?;
    for _ in 0..256 {
        let (reply, _) = oneshot::channel();
        handle.send(Message::Snapshot(fixture.member.session.clone(), reply))?;
    }
    let send_marker = |seal| {
        let (reply, _) = oneshot::channel();
        handle.send(Message::Depart(DepartureRequest {
            session: fixture.member.session.clone(),
            seal: Some(seal),
            reply,
        }))
    };

    assert!(matches!(ingress.seal(send_marker), Err(ActorError::Busy)));

    drop(fixture.actor.inbox.try_recv()?);
    let delivery = sink(&fixture.member);
    let (registration, sender) = request(&fixture.member, &delivery)?;
    ingress.submit(&delivery, || handle.begin_wire_settings(registration))?;
    fixture.actor.inbox.close();
    assert!(matches!(ingress.seal(send_marker), Err(ActorError::Closed)));
    ingress.gate.enqueue(|| Ok(()))?;
    drop(sender);
    fixture.close().await
}

#[tokio::test]
async fn membership_generation_changes_only_after_true_readmission() -> TestResult {
    let (mut fixture, service, _) = Fixture::with_service().await?;
    let request = super::super::departure_tests::admission(&fixture, &service).await?;
    fixture.actor.admit_member(&request)?;
    let member = crate::ws::RoomHandle {
        room: Arc::clone(&fixture.member.room),
        session: request.session.clone(),
    };
    let first = MemberIngress::new(member.clone())?;
    assert!(!fixture.actor.admit_member(&request)?);
    let rejoined = MemberIngress::new(member.clone())?;
    assert!(Arc::ptr_eq(&first.gate, &rejoined.gate));
    let (reply, receiver) = oneshot::channel();

    fixture.actor.dispatch(Message::Depart(DepartureRequest {
        session: request.session.clone(),
        seal: None,
        reply,
    }))?;
    receiver.await??;
    assert!(fixture.actor.admit_member(&request)?);

    let fresh = MemberIngress::new(member)?;
    assert_eq!(first.gate.identity.room, fresh.gate.identity.room);
    assert_ne!(first.gate.identity, fresh.gate.identity);
    let delivery = Delivery::new(request.session.clone());
    assert!(matches!(
        first.submit(&delivery, || Ok(())),
        Err(ActorError::Forbidden)
    ));
    fresh.submit(&delivery, || Ok(()))?;
    drop(request);
    fixture.close().await
}

#[tokio::test]
async fn old_settings_completion_cannot_apply_to_same_player_readmission() -> TestResult {
    let (mut fixture, service, _) = Fixture::with_service().await?;
    let delivery = sink(&fixture.member);
    let (registration, sender) = request(&fixture.member, &delivery)?;
    fixture.actor.begin_wire_settings(registration);
    let other = super::super::departure_tests::admission(&fixture, &service).await?;
    fixture.actor.admit_member(&other)?;
    let player = fixture.member.session.principal().player_id();
    let lease = fixture
        .actor
        .members
        .get(&player)
        .ok_or("member")?
        .lease
        .clone();
    let (reply, receiver) = oneshot::channel();
    fixture.actor.dispatch(Message::Depart(DepartureRequest {
        session: fixture.member.session.clone(),
        seal: None,
        reply,
    }))?;
    receiver.await??;
    let (reply, _) = oneshot::channel();
    fixture
        .actor
        .admit_member(&crate::ws::ownership::AdmissionRequest {
            access: crate::ws::access::AdmissionAccess::default(),
            session: fixture.member.session.clone(),
            lease,
            amount: None,
            reply,
        })?;
    let (reply, receiver) = oneshot::channel();
    fixture.actor.dispatch(Message::Depart(DepartureRequest {
        session: other.session.clone(),
        seal: None,
        reply,
    }))?;
    receiver.await??;
    let revision = fixture.actor.revision;
    let prepared = crate::ws::PreparedSettings::new(
        crate::ws::settings::RoomSettings::parse(
            crate::ws::settings::RoomSettingsInput::defaults("Stale")?,
        )?,
        super::fake::FakeGame::new,
    );
    assert!(sender.send(Ok(prepared)).is_ok());

    let completion = fixture.actor.wire_settings.wait().await;
    fixture.actor.complete_wire_settings(completion)?;

    assert_eq!(fixture.actor.settings.name(), "Unit");
    assert_eq!(fixture.actor.revision, revision);
    drop(other);
    fixture.close().await
}
