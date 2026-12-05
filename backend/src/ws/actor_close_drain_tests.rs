use super::{Fixture, TestResult, fake};
use crate::{
    auth::{AuthMutation, Mutation, MutationProof},
    protocol::{
        dto::{counts::V1, scalars::CommandId},
        events::{CommandStatus, ServerMessage},
    },
    ws::{
        PreparedSettings,
        commands::{ActorError, DepartureRequest, Message},
        delivery::Delivery,
        ownership::AdmissionRequest,
        settings::{RoomSettings, RoomSettingsInput},
        transport::{Operation, WireRequest},
    },
};
use std::sync::Arc;
use tokio::sync::oneshot;

#[tokio::test]
async fn accepted_inbox_is_drained_and_provisional_seats_released_before_terminal() -> TestResult {
    let (mut fixture, service, handle) = Fixture::with_service().await?;
    let session = fixture.member.session.clone();
    let sink = Arc::new(Delivery::new(session.clone()));
    assert!(sink.bind(fixture.member.clone()));
    let (close, closed) = oneshot::channel();
    handle.send(Message::Close(session.clone(), close))?;
    let (departure, departed) = oneshot::channel();
    handle.send(Message::Depart(DepartureRequest {
        session: session.clone(),
        seal: None,
        reply: departure,
    }))?;
    let (check, checked) = oneshot::channel();
    handle.send(Message::CheckSettings(session.clone(), check))?;
    let (replace, replaced) = oneshot::channel();
    handle.send(Message::ReplaceSettings {
        session: session.clone(),
        prepared: PreparedSettings::new(
            RoomSettings::parse(RoomSettingsInput::defaults("Rejected")?)?,
            fake::FakeGame::new,
        ),
        reply: replace,
    })?;
    let command = CommandId(crate::engine::ids::CommandId::from_uuid(
        uuid::Uuid::from_u128(1),
    ));
    handle.send(Message::Wire(WireRequest {
        command,
        session,
        operation: Operation::Snapshot,
        delivery: Arc::clone(&sink),
    }))?;
    let token = guest_token(&service).await?;
    let admitted_session = service.authenticate(token.clone()).await?;
    let lease = service
        .reserve_seat(token.clone(), fixture.member.identity().room_id)
        .await?;
    let (reply, admission) = oneshot::channel();
    handle.send(Message::Admit(AdmissionRequest {
        access: crate::ws::access::AdmissionAccess::default(),
        session: admitted_session.clone(),
        lease,
        amount: None,
        reply,
    }))?;
    let message = fixture.actor.inbox.try_recv()?;
    fixture.actor.dispatch(message)?;
    assert!(fixture.actor.finalize_close()?);
    assert_eq!(closed.await??.value(), 1);
    assert!(matches!(departed.await?, Err(ActorError::Closed)));
    assert!(matches!(checked.await?, Err(ActorError::Closed)));
    assert!(matches!(replaced.await?, Err(ActorError::Closed)));
    assert!(matches!(
        admission.await?,
        Err(crate::ws::admission::AdmissionError::Room)
    ));
    let ack = sink
        .pop()
        .ok_or("drained ACK survives unknown nonsubscriber binding")?;
    assert!(
        matches!(serde_json::from_str::<ServerMessage>(&ack)?, ServerMessage::CommandResult { command_id, revision, status: CommandStatus::Rejected { .. }, .. } if command_id == command && revision.0.value() == 1)
    );
    let other = crate::engine::ids::RoomId::from_uuid(uuid::Uuid::from_u128(2));
    let released = service.reserve_seat(token.clone(), other).await?;
    drop(released);
    let racing = service
        .reserve_seat(token.clone(), fixture.member.identity().room_id)
        .await?;
    let (reply, _) = oneshot::channel();
    assert!(matches!(
        handle.send(Message::Admit(AdmissionRequest {
            access: crate::ws::access::AdmissionAccess::default(),
            session: admitted_session,
            lease: racing,
            amount: None,
            reply
        })),
        Err(ActorError::Closed)
    ));
    drop(service.reserve_seat(token, other).await?);
    sink.push(&ServerMessage::Error {
        protocol_version: V1,
        error: crate::protocol::errors::ProtocolError::RoomUnavailable {},
    });
    assert!(sink.pop().is_some());
    fixture.close().await
}

async fn guest_token(
    service: &crate::auth::AuthService,
) -> Result<crate::auth::SessionToken, Box<dyn std::error::Error>> {
    let address = "127.0.0.1".parse()?;
    let bootstrap = service.session(None, address).await?.token;
    Ok(service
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
        .token)
}
