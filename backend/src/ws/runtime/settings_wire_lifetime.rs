use super::{
    settings_wire_fixture::{BOUND, Fixture, Result},
    settings_wire_races::accepted,
    settings_wire_tests::Case,
};
use crate::protocol::{
    errors::ProtocolError,
    events::{CommandStatus, ServerMessage},
};

impl Fixture {
    pub async fn finish(&mut self) -> Result {
        self.probe.release();
        let stopped = self.join_stop().await.map_err(|error| error.to_string());
        let socket = match self.socket.take() {
            Some(mut socket) => socket.close(None).await.map_err(|error| error.to_string()),
            None => Ok(()),
        };
        let extra = match self.extra.take() {
            Some(mut socket) => socket.close(None).await.map_err(|error| error.to_string()),
            None => Ok(()),
        };
        self.server.abort();
        let server = (&mut self.server).await;
        let rooms = match &mut self.owner {
            Some(owner) => owner.shutdown().await,
            None => Ok(Vec::new()),
        };
        let auth = match &mut self.auth_owner {
            Some(owner) => owner.shutdown().await,
            None => Ok(()),
        };
        self.database.pool().close().await;
        stopped?;
        socket?;
        extra?;
        auth?;
        assert!(server.is_err_and(|error| error.is_cancelled()));
        match rooms {
            Ok(pending) => assert!(pending.is_empty()),
            Err(super::RuntimeError::Actor(crate::ws::commands::ActorError::Invariant))
                if self.probe.fault == super::settings_test_probe::Fault::Panic => {}
            Err(error) => return Err(error.into()),
        }
        Ok(())
    }

    pub async fn join_stop(&mut self) -> Result {
        let completed = match self.stop_done.take() {
            Some(receiver) => receiver.await.map_err(|error| error.to_string()),
            None => Ok(Ok(())),
        };
        let joined = self
            .stop_thread
            .take()
            .is_none_or(|thread| thread.join().is_ok());
        assert!(joined);
        completed??;
        Ok(())
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        self.probe.release();
        self.server.abort();
        drop(self.owner.take());
    }
}

pub(super) async fn disconnect(fixture: &mut Fixture) -> Result {
    fixture.command("update_settings", 20).await?;
    fixture.entered().await?;
    fixture.socket.as_mut().ok_or("socket")?.close(None).await?;
    drop(fixture.socket.take());
    fixture.probe.release();
    tokio::time::timeout(BOUND, fixture.probe.finished()).await?;
    fixture.socket = Some(fixture.connect().await?);
    fixture.command("request_snapshot", 21).await?;
    assert!(
        matches!(fixture.receive().await?, ServerMessage::RoomSnapshot { snapshot, .. }
        if snapshot.revision.0.value() == 1 && snapshot.settings.name == "Held custom")
    );
    accepted(fixture.receive().await?, 21, 1);
    Ok(())
}

pub(super) async fn fault(fixture: &mut Fixture, case: Case) -> Result {
    fixture.command("update_settings", 20).await?;
    if !matches!(case, Case::StartFault) {
        fixture.entered().await?;
        fixture.probe.release();
    }
    let expected = match case {
        Case::PrepareFault => ProtocolError::InvalidSettings {},
        Case::StartFault | Case::Panic | Case::SenderLoss => ProtocolError::Internal {},
        Case::CloseRebind
        | Case::BusyReads
        | Case::Join
        | Case::Disconnect
        | Case::Drop
        | Case::Shutdown
        | Case::BeforeGate
        | Case::AfterSend
        | Case::Revoke
        | Case::GlobalBudget
        | Case::DeferredClose
        | Case::Capacity
        | Case::ShutdownBeforeGate
        | Case::ShutdownAfterSend
        | Case::Queued
        | Case::SeparateRequester => return Err("wrong fault case".into()),
    };
    assert!(
        matches!(fixture.receive().await?, ServerMessage::CommandResult { command_id, revision,
        status: CommandStatus::Rejected { error }, .. }
        if *command_id.0.as_uuid() == uuid::Uuid::from_u128(20) && revision.0.value() == 0 && error == expected)
    );
    fixture.command("request_snapshot", 21).await?;
    assert!(
        matches!(fixture.receive().await?, ServerMessage::RoomSnapshot { snapshot, .. } if snapshot.revision.0.value() == 0)
    );
    accepted(fixture.receive().await?, 21, 0);
    Ok(())
}

pub(super) async fn revoked(fixture: &mut Fixture) -> Result {
    use futures_util::StreamExt;
    let session = fixture.auth.authenticate(fixture.token.clone()).await?;
    let member = fixture.registry.member(&session, fixture.room)?;
    fixture.command("update_settings", 20).await?;
    fixture.entered().await?;
    let mut auth = fixture.auth_owner.take().ok_or("auth owner")?;
    auth.shutdown().await?;
    fixture.probe.release();
    tokio::time::timeout(BOUND, fixture.probe.finished()).await?;
    let frame =
        tokio::time::timeout(BOUND, fixture.socket.as_mut().ok_or("socket")?.next()).await?;
    assert!(!matches!(
        frame,
        Some(Ok(tokio_tungstenite::tungstenite::Message::Text(_)))
    ));
    drop(fixture.socket.take());
    assert!(!session.is_valid());
    assert!(
        !member
            .room
            .owner
            .lock()
            .map_err(|_| "owner lock")?
            .settings
            .visuals()
    );
    Ok(())
}

pub(super) async fn separate_requester(fixture: &mut Fixture) -> Result {
    use futures_util::SinkExt;
    use serde_json::json;
    use tokio_tungstenite::tungstenite::Message;
    fixture.extra = Some(fixture.connect().await?);
    fixture.command("update_settings", 20).await?;
    fixture.entered().await?;
    fixture.extra.as_mut().ok_or("closer")?.send(Message::Text(json!({
        "type":"close","protocolVersion":1,"commandId":uuid::Uuid::from_u128(21).to_string(),
        "roomId":fixture.room.room_id.to_string(),"incarnationId":fixture.room.incarnation_id.to_string()
    }).to_string().into())).await?;
    accepted(
        super::settings_wire_fixture::receive(fixture.extra.as_mut().ok_or("closer")?).await?,
        21,
        1,
    );
    assert!(
        matches!(fixture.receive().await?, ServerMessage::CommandResult { command_id, revision,
        status: CommandStatus::Rejected { error: ProtocolError::RoomUnavailable {} }, .. }
        if *command_id.0.as_uuid() == uuid::Uuid::from_u128(20) && revision.0.value() == 1)
    );
    assert!(
        matches!(super::settings_wire_fixture::receive(fixture.extra.as_mut().ok_or("closer")?).await?,
        ServerMessage::RoomClosed { revision, .. } if revision.0.value() == 1)
    );
    fixture.command("request_snapshot", 22).await?;
    assert!(matches!(
        fixture.receive().await?,
        ServerMessage::Error {
            error: ProtocolError::RoomUnavailable {},
            ..
        }
    ));
    assert!(
        !fixture
            .probe
            .released
            .load(std::sync::atomic::Ordering::Acquire)
    );
    Ok(())
}
