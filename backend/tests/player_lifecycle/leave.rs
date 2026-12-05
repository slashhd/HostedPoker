use super::fixture::{Fixture, Result};
use futures_util::{FutureExt, future::LocalBoxFuture};
use openholdem_backend::{
    engine::{
        ids::PlayerId,
        money::ChipAmount,
        nlhe::{betting::Action, view::PlayerView},
        outcome::PendingOutcome,
    },
    protocol::{errors::ProtocolError, events::ServerMessage},
    ws::{
        commands::{ActionContext, Snapshot},
        nlhe::{NlheAction, NlheAdapter},
    },
};
use serde_json::json;
use std::panic::AssertUnwindSafe;

#[path = "leave/authority.rs"]
mod authority;
#[path = "leave/final_hand.rs"]
mod final_hand;
#[path = "leave/play.rs"]
mod play;
#[path = "leave/rejoin.rs"]
mod rejoin;

fn exercise(
    scenario: impl for<'a> FnOnce(&'a mut Fixture) -> LocalBoxFuture<'a, Result> + 'static,
) -> LocalBoxFuture<'static, Result> {
    Box::pin(async move {
        let mut fixture = Fixture::new(false).await?;
        let result = tokio::time::timeout(
            std::time::Duration::from_secs(30),
            AssertUnwindSafe(scenario(&mut fixture)).catch_unwind(),
        )
        .await;
        let result =
            result.map(|caught| caught.map(|result| result.map_err(|error| error.to_string())));
        let cleanup = fixture.close().await;
        drop(fixture);
        match result {
            Ok(Ok(result)) => {
                cleanup?;
                result.map_err(Into::into)
            }
            Ok(Err(panic)) => {
                drop(cleanup);
                std::panic::resume_unwind(panic)
            }
            Err(error) => {
                cleanup?;
                Err(error.into())
            }
        }
    })
}

#[tokio::test]
async fn authenticated_http_ws_leave_ack_retires_only_departing_member() -> Result {
    let mut fixture = Fixture::new(false).await?;
    let result = AssertUnwindSafe(async {
        fixture.setup(3).await?;
        let before = fixture.snapshot(0).await?;
        let leaving = before.recipient.player_id;

        let (revision, _) = fixture.command(0, json!({"type":"leave_room"})).await?;

        assert_eq!(revision, before.revision.0.checked_next()?);
        let remaining = fixture.snapshot(1).await?;
        assert_eq!(remaining.revision.0, revision);
        assert_eq!(remaining.seats.len(), 2);
        assert!(remaining.seats.iter().all(|seat| seat.player_id != leaving));
        fixture.send(0, json!({"type":"request_snapshot"})).await?;
        assert!(matches!(
            super::fixture::receive(fixture.sockets.first_mut().ok_or("socket")?).await?,
            ServerMessage::Error {
                error: ProtocolError::Forbidden {},
                ..
            }
        ));
        Ok(())
    })
    .catch_unwind()
    .await;
    let result = result.map(|result: Result| result.map_err(|error| error.to_string()));
    let cleanup = fixture.close().await;
    drop(fixture);
    match result {
        Ok(result) => {
            cleanup?;
            result.map_err(Into::into)
        }
        Err(panic) => {
            drop(cleanup);
            std::panic::resume_unwind(panic)
        }
    }
}

async fn observe(f: &Fixture, index: usize) -> Result<Snapshot<PlayerView>> {
    let table = f.table.as_ref().ok_or("table")?;
    let member = table.member(index)?;
    Ok(table.handle.snapshot::<NlheAdapter>(member).await?)
}

async fn act(f: &Fixture, action: Action) -> Result {
    let table = f.table.as_ref().ok_or("table")?;
    let observer = table
        .members
        .iter()
        .find(|member| member.seat().is_ok())
        .ok_or("observer")?;
    let snapshot = table.handle.snapshot::<NlheAdapter>(observer).await?;
    let turn = snapshot.turn.ok_or("turn")?;
    let member = table
        .members
        .iter()
        .find(|m| m.seat().is_ok_and(|s| s.player_id == turn.player))
        .ok_or("actor")?;
    table
        .handle
        .action::<NlheAdapter>(
            member,
            (
                ActionContext {
                    room: snapshot.room,
                    revision: snapshot.revision,
                    hand: turn.hand,
                    turn: turn.id,
                },
                NlheAction {
                    action,
                    selection: None,
                },
            ),
        )
        .await?;
    Ok(())
}

fn cashout(
    departure: play::Departure,
    outcome: &PendingOutcome,
    balance: (PlayerId, ChipAmount),
) -> Result<ChipAmount> {
    use play::Departure;
    let (leaving, stack) = balance;
    Ok(match departure {
        Departure::Undealt => {
            assert_eq!(outcome.start().participants().len(), 2);
            stack
        }
        Departure::Current
        | Departure::Noncurrent
        | Departure::Folded
        | Departure::AllIn
        | Departure::Pending
        | Departure::Failed => {
            assert_eq!(outcome.start().participants().len(), 3);
            let result = outcome
                .results()
                .iter()
                .find(|r| r.player_id() == leaving)
                .ok_or("frozen result")?;
            if matches!(departure, Departure::AllIn) {
                assert!(result.showdown_played());
            }
            result.end_stack()
        }
    })
}
