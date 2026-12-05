use super::{Fixture, Result, exercise, observe};
use futures_util::future::LocalBoxFuture;
use openholdem_backend::{
    engine::{money::ChipAmount, outcome::PendingOutcome},
    protocol::{
        errors::ProtocolError,
        events::{ChangeKind, CommandStatus, ServerMessage},
    },
    ws::settlement_port::SettlementRequest,
};
use serde_json::json;

#[tokio::test]
async fn final_pending_leave_accepts_until_exact_commit_then_releases_last_physical_seat() -> Result
{
    final_frozen_leave(false).await
}

#[tokio::test]
async fn final_failed_leave_accepts_and_new_authenticated_admin_retries_identical_outcome() -> Result
{
    final_frozen_leave(true).await
}

fn final_frozen_leave(failed: bool) -> LocalBoxFuture<'static, Result> {
    exercise(move |f| {
        Box::pin(async move {
            let (mut receipt, outcome) = prepare(f, failed).await?;
            let before = observe(f, 1).await?;
            assert!(before.settling);
            assert_eq!(before.view.seats.len(), 2);
            let occupancy = f.table.as_ref().ok_or("table")?.member(1)?.occupancy()?;
            let (revision, _) = f.command(1, json!({"type":"leave_room"})).await?;
            assert_eq!(revision, before.revision.checked_next()?);
            super::authority::retired(f, 1, occupancy).await?;
            super::authority::retired(f, 0, occupancy).await?;
            f.send(1, json!({"type":"request_snapshot"})).await?;
            assert!(matches!(
                super::super::fixture::receive(f.sockets.get_mut(1).ok_or("socket")?).await?,
                ServerMessage::Error {
                    error: ProtocolError::Forbidden {},
                    ..
                }
            ));

            let token = f.http.fixture.guest().await?;
            let admission = f
                .http
                .fixture
                .registry
                .join(
                    f.http.fixture.context(&token),
                    crate::rooms::join(f.identity()?),
                )
                .await?;
            assert!(admission.handle.seat()?.admin);
            f.sockets
                .push(crate::socket::connect(f.http.address, &token).await?);
            let (_, publication) = f.command(2, json!({"type":"subscribe_room"})).await?;
            assert_eq!(publication.ok_or("joined snapshot")?.seats.len(), 3);
            let table = f.table.as_ref().ok_or("table")?;
            let after = table
                .handle
                .snapshot::<openholdem_backend::ws::nlhe::NlheAdapter>(&admission.handle)
                .await?;
            assert_eq!(
                after.view.seats.iter().take(2).cloned().collect::<Vec<_>>(),
                before.view.seats
            );
            assert_eq!(after.turn, before.turn);
            assert_eq!(after.view.last_result, before.view.last_result);
            assert!(after.settling);
            if failed {
                f.command(2, json!({"type":"resume"})).await?;
                receipt = Some(f.receipt().await?);
            }
            let receipt = receipt.ok_or("receipt")?;
            assert_eq!(receipt.outcome(), &outcome);
            assert!(receipt.acknowledge(outcome.identity()));
            loop {
                if let ServerMessage::RoomUpdated {
                    change_kind: ChangeKind::HandCompleted,
                    ..
                } = super::super::fixture::receive(f.sockets.get_mut(2).ok_or("socket")?).await?
                {
                    break;
                }
            }
            let table = f.table.as_ref().ok_or("table")?;
            let committed = table
                .handle
                .snapshot::<openholdem_backend::ws::nlhe::NlheAdapter>(&admission.handle)
                .await?;
            assert_eq!(committed.view.seats.len(), 1);
            assert!(committed.view.last_result.is_some());
            assert_eq!(
                admission.handle.occupancy()?,
                (1, admission.handle.seat()?.stack)
            );
            let (revision, publication) = f.command(2, json!({"type":"leave_room"})).await?;
            assert_eq!(revision, committed.revision.checked_next()?);
            assert!(publication.is_none());
            let table = f.table.as_ref().ok_or("table")?;
            assert_eq!(table.member(1)?.occupancy()?, (0, ChipAmount::ZERO));
            assert!(table.member(1)?.seat().is_err());
            // The old last result survives release in the same engine and is visible on real admission.
            let admitted = f
                .http
                .fixture
                .registry
                .join(
                    f.http.fixture.context(table.token(0)?),
                    crate::rooms::join(f.identity()?),
                )
                .await?;
            let rescued = table
                .handle
                .snapshot::<openholdem_backend::ws::nlhe::NlheAdapter>(&admitted.handle)
                .await?;
            assert_eq!(rescued.view.last_result, committed.view.last_result);
            assert!(admitted.handle.seat()?.admin);
            Ok(())
        })
    })
}

fn prepare(
    f: &mut Fixture,
    failed: bool,
) -> LocalBoxFuture<'_, Result<(Option<SettlementRequest>, PendingOutcome)>> {
    Box::pin(async move {
        f.setup_native(2).await?;
        f.command(0, json!({"type":"start"})).await?;
        f.command(0, json!({"type":"leave_room"})).await?;
        let receipt = f.receipt().await?;
        let outcome = receipt.outcome().clone();
        if failed {
            assert!(receipt.fail());
            loop {
                if let ServerMessage::RoomUpdated { snapshot, .. } =
                    super::super::fixture::receive(f.sockets.get_mut(1).ok_or("socket")?).await?
                    && matches!(
                        snapshot.phase,
                        openholdem_backend::protocol::dto::views::Phase::PersistenceFailed {}
                    )
                {
                    break;
                }
            }
            Ok((None, outcome))
        } else {
            Ok((Some(receipt), outcome))
        }
    })
}

#[tokio::test]
async fn final_live_all_in_member_leave_rejects_without_erasing_retained_hand() -> Result {
    exercise(|f: &mut Fixture| {
        Box::pin(async move {
            f.setup_native(3).await?;
            f.command(0, json!({"type":"start"})).await?;
            f.act(openholdem_backend::engine::nlhe::betting::Action::AllIn)
                .await?;
            f.command(1, json!({"type":"leave_room"})).await?;
            f.command(2, json!({"type":"leave_room"})).await?;
            let before = observe(f, 0).await?;
            assert!(before.turn.is_some());
            let id = f.send(0, json!({"type":"leave_room"})).await?;
            loop {
                match super::super::fixture::receive(f.sockets.first_mut().ok_or("socket")?).await?
                {
                    ServerMessage::RoomUpdated { .. } => {}
                    ServerMessage::CommandResult {
                        command_id,
                        revision,
                        status,
                        ..
                    } => {
                        assert_eq!(*command_id.0.as_uuid(), id);
                        assert_eq!(revision.0, before.revision);
                        assert_eq!(
                            status,
                            CommandStatus::Rejected {
                                error: ProtocolError::IllegalAction {}
                            }
                        );
                        break;
                    }
                    other => return Err(format!("leave rejection: {other:?}").into()),
                }
            }
            let after = observe(f, 0).await?;
            assert_eq!(after.view, before.view);
            assert_eq!(after.turn, before.turn);
            assert_eq!(
                f.table.as_ref().ok_or("table")?.member(0)?.occupancy()?.0,
                3
            );
            Ok(())
        })
    })
    .await
}
