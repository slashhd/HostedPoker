use super::{Fixture, TestResult};
use crate::ws::{
    commands::{ActorError, DepartureRequest, Message},
    delivery::Delivery,
    ingress::{IngressGate, MemberIngress},
};
use tokio::sync::oneshot;

#[tokio::test]
async fn stale_attempt_cannot_reject_a_later_seal() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let ingress = MemberIngress::new(fixture.member.clone())?;
    let old = ingress.gate.seal(Ok)?;
    ingress.gate.reject_seal(old)?;
    let current = ingress.gate.seal(Ok)?;
    let (reply, receiver) = oneshot::channel();

    fixture.actor.dispatch(Message::Depart(DepartureRequest {
        session: fixture.member.session.clone(),
        seal: Some(old),
        reply,
    }))?;

    assert!(matches!(receiver.await?, Err(ActorError::Forbidden)));
    assert!(matches!(
        ingress.gate.enqueue(|| Ok(())),
        Err(ActorError::Forbidden)
    ));
    ingress.gate.check_seal(current)?;
    fixture.close().await
}

#[tokio::test]
async fn wrong_generation_cannot_reject_current_membership() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let ingress = MemberIngress::new(fixture.member.clone())?;
    let identity = ingress.gate.identity;
    let foreign = IngressGate::new(identity.room, identity.player, u64::MAX);
    let old = foreign.seal(Ok)?;
    let current = ingress.gate.seal(Ok)?;
    let (reply, receiver) = oneshot::channel();

    fixture.actor.dispatch(Message::Depart(DepartureRequest {
        session: fixture.member.session.clone(),
        seal: Some(old),
        reply,
    }))?;

    assert!(matches!(receiver.await?, Err(ActorError::Forbidden)));
    assert!(matches!(
        ingress.gate.enqueue(|| Ok(())),
        Err(ActorError::Forbidden)
    ));
    ingress.gate.check_seal(current)?;
    foreign.check_seal(old)?;
    fixture.close().await
}

#[tokio::test]
async fn foreign_principal_token_neither_releases_nor_reopens_either_member() -> TestResult {
    let (mut fixture, service, _) = Fixture::with_service().await?;
    let other = super::super::super::departure_tests::admission(&fixture, &service).await?;
    fixture.actor.admit_member(&other)?;
    let ingress = MemberIngress::new(fixture.member.clone())?;
    let other_gate = &fixture
        .actor
        .members
        .get(&other.session.principal().player_id())
        .ok_or("other member")?
        .ingress;
    let foreign = other_gate.seal(Ok)?;
    let current = ingress.gate.seal(Ok)?;
    let (reply, receiver) = oneshot::channel();

    fixture.actor.dispatch(Message::Depart(DepartureRequest {
        session: fixture.member.session.clone(),
        seal: Some(foreign),
        reply,
    }))?;

    assert!(matches!(receiver.await?, Err(ActorError::Forbidden)));
    assert_eq!(fixture.actor.members.len(), 2);
    ingress.gate.check_seal(current)?;
    fixture
        .actor
        .members
        .get(&other.session.principal().player_id())
        .ok_or("other member")?
        .ingress
        .check_seal(foreign)?;
    drop(other);
    fixture.close().await
}

#[tokio::test]
async fn failed_enqueue_token_cannot_reject_the_next_attempt() -> TestResult {
    let fixture = Fixture::new().await?;
    let ingress = MemberIngress::new(fixture.member.clone())?;
    let mut failed = None;
    let result = ingress.gate.seal(|attempt| {
        failed = Some(attempt);
        Err::<(), _>(ActorError::Busy)
    });
    assert!(matches!(result, Err(ActorError::Busy)));
    let current = ingress.gate.seal(Ok)?;

    ingress.gate.reject_seal(failed.ok_or("failed attempt")?)?;

    assert!(matches!(
        ingress.gate.enqueue(|| Ok(())),
        Err(ActorError::Forbidden)
    ));
    ingress.gate.check_seal(current)?;
    fixture.close().await
}

#[tokio::test]
async fn native_rejection_reopens_before_reply_is_observed() -> TestResult {
    let (mut fixture, _, handle) = Fixture::with_service().await?;
    let ingress = MemberIngress::new(fixture.member.clone())?;
    let mut departure = std::pin::pin!(handle.depart_between_hands(&ingress.member));
    std::future::poll_fn(|context| {
        assert!(std::future::Future::poll(departure.as_mut(), context).is_pending());
        std::task::Poll::Ready(())
    })
    .await;
    let marker = fixture.actor.inbox.try_recv()?;

    fixture.actor.dispatch(marker)?;

    assert!(matches!(departure.await, Err(ActorError::WouldOrphanRoom)));
    ingress.submit(&Delivery::new(fixture.member.session.clone()), || Ok(()))?;
    fixture.close().await
}

#[tokio::test]
async fn cancelled_reply_does_not_prevent_rejected_seal_rollback() -> TestResult {
    let (mut fixture, _, handle) = Fixture::with_service().await?;
    let ingress = MemberIngress::new(fixture.member.clone())?;
    {
        let mut departure = std::pin::pin!(handle.depart_between_hands(&fixture.member));
        std::future::poll_fn(|context| {
            assert!(std::future::Future::poll(departure.as_mut(), context).is_pending());
            std::task::Poll::Ready(())
        })
        .await;
    }
    let marker = fixture.actor.inbox.try_recv()?;

    fixture.actor.dispatch(marker)?;

    ingress.submit(&Delivery::new(fixture.member.session.clone()), || Ok(()))?;
    fixture.close().await
}

#[tokio::test]
async fn native_success_keeps_the_departed_generation_sealed() -> TestResult {
    let (mut fixture, service, handle) = Fixture::with_service().await?;
    let other = super::super::super::departure_tests::admission(&fixture, &service).await?;
    fixture.actor.admit_member(&other)?;
    let ingress = MemberIngress::new(fixture.member.clone())?;
    let mut departure = std::pin::pin!(handle.depart_between_hands(&ingress.member));
    std::future::poll_fn(|context| {
        assert!(std::future::Future::poll(departure.as_mut(), context).is_pending());
        std::task::Poll::Ready(())
    })
    .await;
    let marker = fixture.actor.inbox.try_recv()?;

    fixture.actor.dispatch(marker)?;

    assert_eq!(
        departure.await?.admin,
        other.session.principal().player_id()
    );
    assert!(matches!(
        ingress.gate.enqueue(|| Ok(())),
        Err(ActorError::Forbidden)
    ));
    drop(other);
    fixture.close().await
}

#[tokio::test]
async fn old_marker_cannot_reopen_or_release_a_readmitted_member() -> TestResult {
    let (mut fixture, service, _) = Fixture::with_service().await?;
    let request = super::super::super::departure_tests::admission(&fixture, &service).await?;
    fixture.actor.admit_member(&request)?;
    let member = crate::ws::RoomHandle {
        room: std::sync::Arc::clone(&fixture.member.room),
        session: request.session.clone(),
    };
    let old = MemberIngress::new(member.clone())?.gate.seal(Ok)?;
    let (reply, receiver) = oneshot::channel();
    fixture.actor.dispatch(Message::Depart(DepartureRequest {
        session: member.session.clone(),
        seal: Some(old),
        reply,
    }))?;
    receiver.await??;
    assert!(fixture.actor.admit_member(&request)?);
    let fresh = MemberIngress::new(member)?;
    let current = fresh.gate.seal(Ok)?;
    let (reply, receiver) = oneshot::channel();

    fixture.actor.dispatch(Message::Depart(DepartureRequest {
        session: fresh.member.session.clone(),
        seal: Some(old),
        reply,
    }))?;

    assert!(matches!(receiver.await?, Err(ActorError::Forbidden)));
    assert!(matches!(
        fresh.gate.enqueue(|| Ok(())),
        Err(ActorError::Forbidden)
    ));
    fresh.gate.check_seal(current)?;
    assert!(fresh.member.seat().is_ok());
    drop(request);
    fixture.close().await
}
