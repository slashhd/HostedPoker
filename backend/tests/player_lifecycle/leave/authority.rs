use super::{Fixture, Result, exercise};
use openholdem_backend::protocol::{
    errors::ProtocolError,
    events::{CommandStatus, ServerMessage},
};
use serde_json::json;

#[tokio::test]
async fn final_member_leave_accepts_and_revokes_room_authority() -> Result {
    exercise(|f: &mut Fixture| Box::pin(async move {
        f.setup(1).await?;
        let before = f.snapshot(0).await?;
        let id = f.send(0, json!({"type":"leave_room"})).await?;
        assert!(matches!(super::super::fixture::receive(f.sockets.first_mut().ok_or("socket")?).await?,
            ServerMessage::CommandResult { command_id, revision, status: CommandStatus::Accepted {}, .. }
                if *command_id.0.as_uuid() == id && revision.0 == before.revision.0.checked_next()?));
        f.send(0, json!({"type":"request_snapshot"})).await?;
        assert!(matches!(super::super::fixture::receive(f.sockets.first_mut().ok_or("socket")?).await?,
            ServerMessage::Error { error: ProtocolError::Forbidden {}, .. }));
        let token = f.tokens.first().ok_or("token")?;
        let session = f.http.fixture.service.authenticate(token.clone()).await?;
        tokio::time::pause();
        tokio::time::advance(std::time::Duration::from_secs(29)).await;
        let listing = f.http.fixture.registry.lobby_snapshot(&session).await?;
        assert_eq!(listing.rooms.len(), 1);
        assert_eq!(u32::from(listing.rooms.first().ok_or("empty room")?.occupied_seats), 0);
        tokio::time::resume();
        let admission = f.http.fixture.registry.create(
            f.http.fixture.context(token), crate::rooms::creation("Released global lease", 2)?
        ).await?;
        assert!(admission.handle.seat()?.admin);
        Ok(())
    })).await
}

#[tokio::test]
async fn foreign_and_stale_incarnation_leave_cannot_retire_member() -> Result {
    exercise(|f: &mut Fixture| {
        Box::pin(async move {
            f.setup(2).await?;
            let before = f.snapshot(0).await?;
            let foreign = f.http.fixture.guest().await?;
            f.sockets
                .push(crate::socket::connect(f.http.address, &foreign).await?);
            f.send(2, json!({"type":"leave_room"})).await?;
            assert!(matches!(
                super::super::fixture::receive(f.sockets.get_mut(2).ok_or("socket")?).await?,
                ServerMessage::Error {
                    error: ProtocolError::Forbidden {},
                    ..
                }
            ));
            let exact = f.identity()?;
            f.room = Some(openholdem_backend::ws::RoomIdentity {
                incarnation_id: uuid::Uuid::nil(),
                ..exact
            });
            f.send(0, json!({"type":"leave_room"})).await?;
            assert!(matches!(
                super::super::fixture::receive(f.sockets.first_mut().ok_or("socket")?).await?,
                ServerMessage::Error {
                    error: ProtocolError::RoomUnavailable {},
                    ..
                }
            ));
            f.room = Some(exact);
            assert_eq!(f.snapshot(0).await?.seats, before.seats);
            Ok(())
        })
    })
    .await
}

pub(super) async fn retired(
    f: &Fixture,
    index: usize,
    occupancy: (usize, openholdem_backend::engine::money::ChipAmount),
) -> Result {
    use openholdem_backend::ws::nlhe::NlheAdapter;
    let table = f.table.as_ref().ok_or("table")?;
    let member = table.member(index)?;
    assert!(member.seat().is_err());
    assert!(table.handle.snapshot::<NlheAdapter>(member).await.is_err());
    assert_eq!(table.member(1)?.occupancy()?, occupancy);
    Ok(())
}

pub(super) async fn rejoin(f: &Fixture, index: usize) -> Result<openholdem_backend::ws::Admission> {
    let table = f.table.as_ref().ok_or("table")?;
    let context = f.http.fixture.context(table.token(index)?);
    let room = crate::rooms::join(f.identity()?);
    Ok(f.http.fixture.registry.join(context, room).await?)
}
