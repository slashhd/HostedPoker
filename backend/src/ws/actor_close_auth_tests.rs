use super::{Fixture, TestResult, departure_tests::admission};
use crate::{
    auth::{AuthError, Clock, Timestamp},
    protocol::events::ServerMessage,
    ws::{RoomHandle, commands::ActorError, delivery::Delivery},
};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

#[derive(Debug)]
struct AuthClock(AtomicU64);

impl Clock for AuthClock {
    fn now(&self) -> Result<Timestamp, AuthError> {
        Timestamp::new(self.0.load(Ordering::SeqCst))
    }
}

#[tokio::test]
async fn expired_requester_cannot_drain_terminal_but_healthy_subscriber_can() -> TestResult {
    let clock = Arc::new(AuthClock(AtomicU64::new(10)));
    let (mut fixture, service, _) = Fixture::with_clock(clock.clone()).await?;
    clock.0.store(11, Ordering::SeqCst);
    let guest = admission(&fixture, &service).await?;
    fixture.actor.admit_member(&guest)?;
    let healthy_member = RoomHandle {
        room: Arc::clone(&fixture.member.room),
        session: guest.session.clone(),
    };
    let healthy = Arc::new(Delivery::new(guest.session.clone()));
    assert!(healthy.bind(healthy_member));
    drop(guest);
    let expired = Arc::new(Delivery::new(fixture.member.session.clone()));
    assert!(expired.bind(fixture.member.clone()));
    fixture.actor.subscribers.push(Arc::downgrade(&healthy));
    fixture
        .actor
        .request_close(&fixture.member.session, Some(Arc::downgrade(&expired)))?;
    clock.0.store(86_410, Ordering::SeqCst);

    assert!(fixture.actor.finalize_close()?);

    assert!(!expired.is_open());
    assert!(expired.pop().is_none());
    assert!(healthy.is_open());
    assert!(matches!(
        serde_json::from_str::<ServerMessage>(&healthy.pop().ok_or("healthy terminal")?)?,
        ServerMessage::RoomClosed { .. }
    ));
    fixture.close().await
}

#[tokio::test]
async fn expired_admin_and_nonadmin_requests_leave_intent_absent() -> TestResult {
    let clock = Arc::new(AuthClock(AtomicU64::new(10)));
    let (mut fixture, service, _) = Fixture::with_clock(clock.clone()).await?;
    clock.0.store(11, Ordering::SeqCst);
    let guest = admission(&fixture, &service).await?;
    fixture.actor.admit_member(&guest)?;
    assert!(matches!(
        fixture.actor.request_close(&guest.session, None),
        Err(ActorError::Forbidden)
    ));
    clock.0.store(86_410, Ordering::SeqCst);
    let revision = fixture.actor.revision;

    assert!(matches!(
        fixture.actor.request_close(&fixture.member.session, None),
        Err(ActorError::Forbidden)
    ));

    assert!(fixture.actor.close_intent.is_none());
    assert_eq!(fixture.actor.revision, revision);
    assert!(fixture.actor.snapshot(&guest.session).is_ok());
    drop(guest);
    fixture.close().await
}
