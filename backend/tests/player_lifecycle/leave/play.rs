use super::{Fixture, Result, act, authority, cashout, exercise, observe};
use openholdem_backend::{
    engine::{
        ids::PlayerId,
        money::ChipAmount,
        nlhe::{
            betting::Action,
            view::{PlayerView, SeatStatus},
        },
        outcome::PendingOutcome,
    },
    protocol::events::{ChangeKind, ServerMessage},
    ws::{commands::Snapshot, settlement_port::SettlementRequest},
};
use serde_json::json;

#[derive(Clone, Copy)]
pub(super) enum Departure {
    Current,
    Noncurrent,
    Folded,
    AllIn,
    Undealt,
    Pending,
    Failed,
}

#[tokio::test]
async fn current_leave_replaces_turn_and_releases_only_post_commit() -> Result {
    exercise(|f| Box::pin(scenario(f, Departure::Current))).await
}
#[tokio::test]
async fn noncurrent_leave_preserves_entire_turn_until_exact_settlement() -> Result {
    exercise(|f| Box::pin(scenario(f, Departure::Noncurrent))).await
}
#[tokio::test]
async fn folded_leave_preserves_hand_without_duplicate_action() -> Result {
    exercise(|f| Box::pin(scenario(f, Departure::Folded))).await
}
#[tokio::test]
async fn all_in_leave_preserves_showdown_and_cashes_out_post_award_balance() -> Result {
    exercise(|f| Box::pin(scenario(f, Departure::AllIn))).await
}
#[tokio::test]
async fn undealt_leave_defers_reservation_release_until_running_hand_commits() -> Result {
    exercise(|f| Box::pin(scenario(f, Departure::Undealt))).await
}
#[tokio::test]
async fn settling_leave_retains_exact_outcome_and_releases_on_commit() -> Result {
    exercise(|f| Box::pin(scenario(f, Departure::Pending))).await
}
#[tokio::test]
async fn failed_settlement_leave_retains_accounting_until_exact_retry_succeeds() -> Result {
    exercise(|f| Box::pin(scenario(f, Departure::Failed))).await
}

async fn prepare(
    f: &mut Fixture,
    departure: Departure,
) -> Result<(Option<SettlementRequest>, Option<PendingOutcome>)> {
    f.setup_native(3).await?;
    if matches!(departure, Departure::Undealt) {
        f.command(2, json!({"type":"set_sit_out","sitOut":true}))
            .await?;
    }
    f.command(0, json!({"type":"start"})).await?;
    match departure {
        Departure::Folded => act(f, Action::Fold).await?,
        Departure::AllIn => act(f, Action::AllIn).await?,
        Departure::Pending | Departure::Failed => {
            act(f, Action::Fold).await?;
            act(f, Action::Fold).await?;
        }
        Departure::Current | Departure::Noncurrent | Departure::Undealt => {}
    }
    let mut held = if matches!(departure, Departure::Pending | Departure::Failed) {
        Some(f.receipt().await?)
    } else {
        None
    };
    let frozen = held.as_ref().map(|request| request.outcome().clone());
    if matches!(departure, Departure::Failed) {
        assert!(held.take().ok_or("receipt")?.fail());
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
    }
    Ok((held, frozen))
}

fn assert_hand(
    departure: Departure,
    snapshots: (&Snapshot<PlayerView>, &Snapshot<PlayerView>),
    leaving: PlayerId,
) -> Result<ChipAmount> {
    let (before, after) = snapshots;
    match departure {
        Departure::Current => {
            assert_ne!(after.turn, before.turn);
            assert_eq!(
                after.turn.ok_or("fresh")?.generation,
                before.turn.ok_or("old")?.generation + 1
            );
        }
        Departure::Noncurrent
        | Departure::Folded
        | Departure::AllIn
        | Departure::Undealt
        | Departure::Pending
        | Departure::Failed => assert_eq!(after.turn, before.turn),
    }
    let leaving_seat = after
        .view
        .seats
        .iter()
        .find(|s| s.player_id == leaving)
        .ok_or("retained seat")?;
    let old_seat = before
        .view
        .seats
        .iter()
        .find(|s| s.player_id == leaving)
        .ok_or("old seat")?;
    assert_eq!(leaving_seat.stack, old_seat.stack);
    assert_eq!(leaving_seat.hand_commitment, old_seat.hand_commitment);
    match departure {
        Departure::Current | Departure::Noncurrent | Departure::Folded => {
            assert_eq!(leaving_seat.status, SeatStatus::Folded);
        }
        Departure::AllIn => assert_eq!(leaving_seat.status, SeatStatus::AllIn),
        Departure::Undealt | Departure::Pending | Departure::Failed => {
            assert_eq!(after.view, before.view);
        }
    }
    Ok(old_seat.stack)
}

async fn scenario(f: &mut Fixture, departure: Departure) -> Result {
    let (mut held, frozen) = prepare(f, departure).await?;
    let index = match departure {
        Departure::Noncurrent | Departure::Undealt => 2,
        Departure::Current | Departure::Folded | Departure::AllIn => 1,
        Departure::Pending | Departure::Failed => 0,
    };
    let observer = usize::from(index == 0);
    let before = observe(f, observer).await?;
    let table = f.table.as_ref().ok_or("table")?;
    let leaving = table.player(index)?;
    let occupancy = table.member(1)?.occupancy()?;

    let (revision, _) = f.command(index, json!({"type":"leave_room"})).await?;

    let after = observe(f, observer).await?;
    assert_eq!(revision, before.revision.checked_next()?);
    let old_stack = assert_hand(departure, (&before, &after), leaving)?;
    authority::retired(f, index, occupancy).await?;
    if matches!(departure, Departure::Failed) {
        f.command(1, json!({"type":"resume"})).await?;
        held = Some(f.receipt().await?);
    }
    while observe(f, observer).await?.turn.is_some() {
        act(
            f,
            if matches!(departure, Departure::AllIn) {
                Action::AllIn
            } else {
                Action::Fold
            },
        )
        .await?;
    }
    let request = match held {
        Some(request) => request,
        None => f.receipt().await?,
    };
    if let Some(frozen) = frozen {
        assert_eq!(request.outcome(), &frozen);
    }
    let outcome = request.outcome().clone();
    let cashout = cashout(departure, &outcome, (leaving, old_stack))?;
    let pending = observe(f, observer).await?;
    assert!(pending.view.last_result.is_none());
    assert!(request.acknowledge(outcome.identity()));
    let completed = loop {
        if let ServerMessage::RoomUpdated {
            change_kind: ChangeKind::HandCompleted,
            snapshot,
            ..
        } = super::super::fixture::receive(f.sockets.get_mut(observer).ok_or("socket")?).await?
        {
            break snapshot;
        }
    };
    assert_eq!(completed.revision.0, pending.revision.checked_next()?);
    let committed = observe(f, observer).await?;
    assert_eq!(committed.view.seats.len(), 2);
    assert!(committed.view.seats.iter().all(|s| s.player_id != leaving));
    assert!(committed.view.last_result.is_some());
    let table = f.table.as_ref().ok_or("table")?;
    assert_eq!(
        table.member(observer)?.occupancy()?,
        (2, occupancy.1.checked_sub(cashout)?)
    );
    assert_eq!(
        committed
            .view
            .seats
            .iter()
            .try_fold(ChipAmount::ZERO, |total, seat| total
                .checked_add(seat.stack))?,
        occupancy.1.checked_sub(cashout)?
    );
    assert!(authority::rejoin(f, index).await.is_ok());
    Ok(())
}
