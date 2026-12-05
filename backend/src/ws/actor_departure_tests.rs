use super::{Fixture, TestResult, fake};
use crate::{
    auth::{AuthMutation, Mutation, MutationProof},
    engine::{money::Revision, traits::GameEngine},
    ws::{
        PreparedSettings, RoomHandle,
        commands::{ActorError, DepartureRequest, Message},
        delivery::Delivery,
        ownership::{AdmissionRequest, OwnerState},
        settings::{RoomSettings, RoomSettingsInput},
    },
};
use std::sync::Arc;
use tokio::sync::oneshot;

pub(super) async fn admission(
    fixture: &Fixture,
    service: &crate::auth::AuthService,
) -> Result<AdmissionRequest, Box<dyn std::error::Error>> {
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
        .reserve_seat(token, fixture.member.identity().room_id)
        .await?;
    let (reply, _) = oneshot::channel();
    Ok(AdmissionRequest {
        access: crate::ws::access::AdmissionAccess::default(),
        session,
        lease,
        amount: None,
        reply,
    })
}

#[tokio::test]
async fn selector_uses_live_authentication_then_order_then_seat_index() -> TestResult {
    let (mut fixture, service, _) = Fixture::with_service().await?;
    let first = admission(&fixture, &service).await?;
    let second = admission(&fixture, &service).await?;
    fixture.actor.admit_member(&first)?;
    fixture.actor.admit_member(&second)?;
    let departing = fixture.member.session.principal().player_id();
    let older = first.session.principal().player_id();
    let younger = second.session.principal().player_id();
    assert_eq!(fixture.actor.successor(departing), Some(older));
    let younger_sink = Arc::new(Delivery::new(second.session.clone()));
    fixture
        .actor
        .subscribers
        .push(Arc::downgrade(&younger_sink));
    assert_eq!(fixture.actor.successor(departing), Some(younger));
    let older_sink = Arc::new(Delivery::new(first.session.clone()));
    fixture.actor.subscribers.push(Arc::downgrade(&older_sink));
    assert_eq!(fixture.actor.successor(departing), Some(older));
    fixture
        .actor
        .members
        .get_mut(&younger)
        .ok_or("member")?
        .presence_order = 1;
    assert_eq!(fixture.actor.successor(departing), Some(older));
    fixture.actor.members.get_mut(&older).ok_or("member")?.index = 5;
    assert_eq!(fixture.actor.successor(departing), Some(younger));
    younger_sink.close();
    older_sink.close();
    assert_eq!(fixture.actor.successor(departing), Some(younger));
    drop((first, second, younger_sink, older_sink));
    fixture.close().await
}

#[tokio::test]
async fn admission_counter_advances_only_on_new_success_and_preserves_settings_replacement()
-> TestResult {
    let (mut fixture, service, _) = Fixture::with_service().await?;
    let session = fixture.member.session.clone();
    fixture.actor.next_presence_order = 9;
    fixture.actor.replace_settings(
        &session,
        PreparedSettings::new(
            RoomSettings::parse(RoomSettingsInput::defaults("Replacement")?)?,
            fake::FakeGame::new,
        ),
    )?;
    assert_eq!(fixture.actor.next_presence_order, 9);
    assert_eq!(
        fixture
            .actor
            .members
            .values()
            .next()
            .ok_or("creator")?
            .presence_order,
        0
    );
    assert!(fixture.member.seat()?.admin);
    let request = admission(&fixture, &service).await?;
    assert!(fixture.actor.admit_member(&request)?);
    assert_eq!(fixture.actor.next_presence_order, 10);
    assert!(!fixture.actor.admit_member(&request)?);
    assert_eq!(fixture.actor.next_presence_order, 10);
    let failed = admission(&fixture, &service).await?;
    fixture.actor.next_presence_order = u64::MAX;
    let revision = fixture.actor.revision;
    assert!(fixture.actor.admit_member(&failed).is_err());
    assert_eq!(fixture.actor.revision, revision);
    assert_eq!(fixture.actor.members.len(), 2);
    assert_eq!(fixture.actor.next_presence_order, u64::MAX);
    fixture.actor.next_presence_order = 10;
    let successor = request.session.principal().player_id();
    drop((request, failed));
    let (reply, receiver) = oneshot::channel();
    fixture.actor.dispatch(Message::Depart(DepartureRequest {
        session,
        seal: None,
        reply,
    }))?;
    assert_eq!(receiver.await??.admin, successor);
    assert_eq!(fixture.actor.next_presence_order, 10);
    assert!(
        fixture
            .actor
            .members
            .get(&successor)
            .ok_or("successor")?
            .admin
    );
    fixture.close().await
}

#[tokio::test]
async fn revision_overflow_stops_departure_without_engine_release_or_accepted_receipt() -> TestResult
{
    let (mut fixture, service, _) = Fixture::with_service().await?;
    let request = admission(&fixture, &service).await?;
    fixture.actor.admit_member(&request)?;
    fixture.actor.revision = Revision::new(u64::MAX);
    let player = fixture.member.session.principal().player_id();
    let (reply, receiver) = oneshot::channel();

    let result = fixture.actor.dispatch(Message::Depart(DepartureRequest {
        session: fixture.member.session.clone(),
        seal: None,
        reply,
    }));

    assert!(matches!(result, Err(ActorError::Invariant)));
    assert!(receiver.await.is_err());
    assert!(fixture.actor.engine.project_for(player).is_ok());
    assert_eq!(fixture.actor.members.len(), 2);
    drop(request);
    fixture.close().await
}

#[tokio::test]
async fn post_release_projection_failure_is_actor_fatal_and_has_no_accepted_receipt() -> TestResult
{
    let (mut fixture, service, handle) = Fixture::with_service().await?;
    let request = admission(&fixture, &service).await?;
    fixture.actor.admit_member(&request)?;
    let remaining = RoomHandle {
        room: Arc::clone(&fixture.actor.room),
        session: request.session.clone(),
    };
    let sink = Arc::new(Delivery::new(request.session.clone()));
    fixture.actor.subscribers.push(Arc::downgrade(&sink));
    let room = Arc::clone(&fixture.actor.room);
    drop(request);
    let Fixture {
        actor,
        settlements: _,
        member,
        mut runtime,
        database,
        _disk,
    } = fixture;
    let task = tokio::spawn(actor.run());

    let departure = handle.depart_between_hands(&member).await;
    let result = task.await;

    runtime.shutdown().await?;
    database.pool().close().await;
    assert!(matches!(departure, Err(ActorError::Closed)));
    assert!(matches!(result?, Err(ActorError::Invariant)));
    assert!(!sink.is_open());
    drop(sink);
    assert!(remaining.seat().is_err());
    assert!(matches!(
        room.owner.lock().map_err(|_| "owner")?.state,
        OwnerState::Stopped
    ));
    Ok(())
}
