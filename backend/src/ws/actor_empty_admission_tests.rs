use super::{Fixture, TestResult, accepted, drain, enqueue, sink};
use crate::{
    auth::{AuthMutation, Mutation, MutationProof},
    engine::{ids::RoomId, money::ChipAmount},
    ws::{
        commands::{ActorError, Message},
        ownership::{AdmissionRequest, OwnerState},
    },
};
use std::{sync::Arc, time::Duration};
use tokio::sync::oneshot;

#[tokio::test]
async fn poisoned_owner_admission_to_empty_room_stops_actor_and_releases_seat_lease() -> TestResult
{
    let (mut f, service, handle) = Fixture::with_service().await?;
    let delivery = sink(&f.member);
    enqueue(&handle, &f.member, &delivery)?;
    drain(&mut f)?;
    accepted(&delivery)?;
    assert!(f.actor.empty.deadline.is_some());
    assert!(f.actor.members.is_empty());
    assert_eq!(f.actor.circulating, ChipAmount::ZERO);

    let address = "127.0.0.1".parse()?;
    let bootstrap = service.session(None, address).await?.token;
    let token = service
        .mutate(AuthMutation {
            proof: MutationProof::new(
                bootstrap.clone(),
                [
                    "https://poker.example",
                    "application/json",
                    bootstrap.csrf().expose(),
                ],
            )?,
            mutation: Mutation::Guest,
            address,
        })
        .await?
        .token;
    let session = service.authenticate(token.clone()).await?;
    let lease = service
        .reserve_seat(token.clone(), f.member.identity().room_id)
        .await?;
    let room = Arc::clone(&f.actor.room);
    std::thread::scope(|scope| {
        let poisoned = scope.spawn(|| {
            let _guard = room.owner.lock().expect("test owner lock");
            std::panic::resume_unwind(Box::new("intentional owner poison"));
        });
        assert!(poisoned.join().is_err());
    });
    let subscriber = Arc::new(crate::ws::delivery::Delivery::new(session.clone()));
    f.actor.subscribers.push(Arc::downgrade(&subscriber));
    let (reply, receiver) = oneshot::channel();
    handle.send(Message::Admit(AdmissionRequest {
        access: crate::ws::access::AdmissionAccess::default(),
        session: session.clone(),
        lease,
        amount: None,
        reply,
    }))?;
    let Fixture {
        actor,
        settlements: _,
        member: _,
        mut runtime,
        database,
        _disk,
    } = f;

    let (completion, reply) = tokio::join!(
        tokio::time::timeout(Duration::from_secs(1), actor.run()),
        receiver,
    );
    let released = service
        .reserve_seat(token, RoomId::from_uuid(uuid::Uuid::nil()))
        .await;
    runtime.shutdown().await?;
    database.pool().close().await;

    assert!(
        matches!(completion, Ok(Err(ActorError::Invariant))),
        "actor survived failed admission: reply={reply:?}, completion={completion:?}"
    );
    assert!(reply.is_err(), "fatal admission must cancel its reply");
    assert!(!subscriber.is_open());
    let owner = room
        .owner
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    assert!(matches!(owner.state, OwnerState::Stopped));
    drop(owner);
    let (reply, _) = oneshot::channel();
    assert!(matches!(
        handle.send(Message::Snapshot(session, reply)),
        Err(ActorError::Closed)
    ));
    drop(released?);
    Ok(())
}
