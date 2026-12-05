use super::{Fixture, TestResult};
use crate::ws::{
    commands::{ActorError, DepartureRequest, Message},
    ingress::MemberIngress,
};
use std::{
    sync::{Arc, mpsc},
    time::Duration,
};
use tokio::sync::oneshot;

#[tokio::test]
async fn actor_rejection_does_not_acquire_owner_while_reopening_gate() -> TestResult {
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
    let room = Arc::clone(&fixture.actor.room);
    let owner = room.owner.lock().map_err(|_| "owner")?;
    let (finished, completion) = mpsc::sync_channel(1);

    let result = std::thread::scope(|scope| {
        let dispatch = scope.spawn(|| finished.send(fixture.actor.dispatch(marker)));
        let completed_while_owner_locked = completion.recv_timeout(Duration::from_secs(5));
        drop(owner);
        assert!(dispatch.join().is_ok_and(|sent| sent.is_ok()));
        completed_while_owner_locked
    });

    result??;
    assert!(matches!(receiver.await?, Err(ActorError::WouldOrphanRoom)));
    ingress.gate.enqueue(|| Ok(()))?;
    fixture.close().await
}

#[tokio::test]
async fn actor_rejection_waits_for_enqueue_to_publish_its_exact_seal() -> TestResult {
    let (mut fixture, _, handle) = Fixture::with_service().await?;
    let ingress = MemberIngress::new(fixture.member.clone())?;
    let (reply, receiver) = oneshot::channel();
    let (sent, enqueued) = mpsc::sync_channel(0);
    let (resume, resumed) = mpsc::sync_channel(0);
    let (started, dispatching) = mpsc::sync_channel(0);
    let session = fixture.member.session.clone();

    std::thread::scope(|scope| -> Result<(), ActorError> {
        let submit_ingress = &ingress;
        let seal = scope.spawn(move || {
            submit_ingress.seal(|attempt| {
                handle.send(Message::Depart(DepartureRequest {
                    session,
                    seal: Some(attempt),
                    reply,
                }))?;
                sent.send(()).map_err(|_| ActorError::Invariant)?;
                resumed
                    .recv_timeout(Duration::from_secs(5))
                    .map_err(|_| ActorError::Invariant)
            })
        });
        enqueued
            .recv_timeout(Duration::from_secs(5))
            .map_err(|_| ActorError::Invariant)?;
        let marker = fixture
            .actor
            .inbox
            .try_recv()
            .map_err(|_| ActorError::Invariant)?;
        let dispatch = scope.spawn(|| {
            started.send(()).map_err(|_| ActorError::Invariant)?;
            fixture.actor.dispatch(marker)
        });
        dispatching
            .recv_timeout(Duration::from_secs(5))
            .map_err(|_| ActorError::Invariant)?;
        resume.send(()).map_err(|_| ActorError::Invariant)?;
        seal.join().map_err(|_| ActorError::Invariant)??;
        dispatch.join().map_err(|_| ActorError::Invariant)??;
        Ok(())
    })?;

    assert!(matches!(receiver.await?, Err(ActorError::WouldOrphanRoom)));
    ingress.gate.enqueue(|| Ok(()))?;
    fixture.close().await
}
