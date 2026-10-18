use super::{
    rooms::{Fixture, TestResult},
    support::{Poker, context},
};
use openholdem_backend::{
    engine::{
        ids::{HandId, TurnId},
        money::Revision,
        nlhe::{betting::Action, view::SeatStatus},
    },
    ws::{
        clock::MonotonicClock,
        commands::ActorError,
        nlhe::{NlheAction, NlheAdapter},
    },
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use tokio::time::Instant;
use uuid::Uuid;

#[derive(Debug)]
struct Clock {
    origin: Instant,
    millis: AtomicU64,
}
impl MonotonicClock for Clock {
    fn now(&self) -> Instant {
        self.origin + Duration::from_millis(self.millis.load(Ordering::SeqCst))
    }
}

#[tokio::test]
async fn idle_mailbox_deadline_folds_without_a_client_action() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let mut poker = Poker::new(&mut fixture).await?;
    tokio::time::pause();
    let before = poker.start().await?;
    tokio::time::advance(Duration::from_millis(29_999)).await;
    assert_eq!(poker.snapshot().await?.revision, before.revision);

    tokio::time::advance(Duration::from_millis(1)).await;
    let request = tokio::time::timeout(Duration::from_secs(1), poker.settlements.recv())
        .await?
        .ok_or(ActorError::Closed)?;

    assert_eq!(
        request.outcome().identity().hand_id(),
        context(&before)?.hand
    );
    let after = poker.snapshot().await?;
    assert!(after.settling && after.turn.is_none());
    assert_eq!(after.revision, before.revision.checked_next()?);
    assert_eq!(
        after
            .view
            .seats
            .iter()
            .filter(|seat| seat.status == SeatStatus::Folded)
            .count(),
        1
    );
    drop(request);
    tokio::time::resume();
    poker.close().await?;
    fixture.close().await
}

#[tokio::test]
async fn deadline_action_wins_before_but_never_at_or_after_boundary() -> TestResult {
    for millis in [29_999, 30_000, 30_001] {
        let mut fixture = Fixture::new().await?;
        let clock = Arc::new(Clock {
            origin: Instant::now(),
            millis: AtomicU64::new(0),
        });
        let mut poker = Poker::with_clock(&mut fixture, clock.clone()).await?;
        let before = poker.start().await?;
        clock.millis.store(millis, Ordering::SeqCst);
        let result = poker.act(&before, Action::Call).await;
        let after = poker.snapshot().await?;
        if millis < 30_000 {
            result?;
            assert!(!after.settling);
            assert_eq!(
                after
                    .view
                    .seats
                    .iter()
                    .map(|seat| seat.stack.value())
                    .sum::<u64>(),
                3960
            );
        } else {
            assert!(matches!(result, Err(ActorError::Stale)));
            assert!(after.settling && after.turn.is_none());
            assert_eq!(
                after
                    .view
                    .seats
                    .iter()
                    .filter(|seat| seat.status == SeatStatus::Folded)
                    .count(),
                1
            );
            assert_eq!(
                after
                    .view
                    .seats
                    .iter()
                    .map(|seat| seat.stack.value())
                    .sum::<u64>(),
                3970
            );
            assert!(after.view.last_result.is_none() && after.view.showdown_reveals.is_empty());
            let pending = poker.settlements.recv().await.ok_or(ActorError::Closed)?;
            assert_eq!(
                pending.outcome().identity().hand_id(),
                before.turn.ok_or(ActorError::Stale)?.hand
            );
        }
        assert_eq!(after.revision, before.revision.checked_next()?);
        poker.close().await?;
        fixture.close().await?;
        drop(fixture);
    }
    Ok(())
}

#[tokio::test]
async fn stale_context_illegal_actions_and_non_admin_start_preserve_state() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let poker = Poker::new(&mut fixture).await?;
    let before = poker.start().await?;
    let correct = context(&before)?;
    let mut room = correct.room;
    room.incarnation_id = Uuid::nil();
    for stale in [
        super::backend::ws::commands::ActionContext { room, ..correct },
        super::backend::ws::commands::ActionContext {
            hand: HandId::from_uuid(Uuid::nil()),
            ..correct
        },
        super::backend::ws::commands::ActionContext {
            turn: TurnId::from_uuid(Uuid::nil()),
            ..correct
        },
        super::backend::ws::commands::ActionContext {
            revision: Revision::new(0),
            ..correct
        },
    ] {
        assert!(matches!(
            poker
                .handle
                .action::<NlheAdapter>(
                    &poker.members[0],
                    (
                        stale,
                        NlheAction {
                            action: Action::Call,
                            selection: None
                        }
                    )
                )
                .await,
            Err(ActorError::Stale)
        ));
    }
    assert!(poker.act(&before, Action::Check).await.is_err());
    assert!(matches!(
        poker.handle.start(&poker.members[1]).await,
        Err(ActorError::Forbidden)
    ));
    assert!(poker.handle.start(&poker.members[0]).await.is_err());
    let after = poker.snapshot().await?;
    assert_eq!(after.revision, before.revision);
    assert_eq!(after.turn, before.turn);
    assert_eq!(after.view, before.view);
    poker.close().await?;
    fixture.close().await
}

#[tokio::test]
async fn all_in_player_is_never_timed_out_while_other_players_check() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let mut poker = Poker::new(&mut fixture).await?;
    let guest = fixture.guest().await?;
    let mut join = super::rooms::join(poker.members[0].identity());
    join.buy_in = Some(super::backend::engine::money::ChipAmount::new(1000)?);
    let third = fixture.registry.join(fixture.context(&guest), join).await?;
    tokio::time::pause();
    let before = poker.start().await?;
    let all_in = third.handle.seat()?.player_id;
    poker.act(&before, Action::Call).await?;
    let second = poker.snapshot().await?;
    poker.act(&second, Action::Call).await?;
    let last = poker.snapshot().await?;
    poker
        .handle
        .action::<NlheAdapter>(
            &third.handle,
            (
                context(&last)?,
                NlheAction {
                    action: Action::AllIn,
                    selection: None,
                },
            ),
        )
        .await?;
    for _ in 0..2 {
        let call = poker.snapshot().await?;
        poker.act(&call, Action::Call).await?;
    }
    for _ in 0..6 {
        let live = poker.snapshot().await?;
        let turn = live.turn.ok_or(ActorError::Stale)?;
        assert_ne!(turn.player, all_in);
        tokio::time::advance(Duration::from_secs(30)).await;
        assert!(matches!(
            poker.act(&live, Action::Check).await,
            Err(ActorError::Stale)
        ));
    }
    let terminal = poker.snapshot().await?;
    assert!(terminal.turn.is_none() && terminal.settling);
    tokio::time::advance(Duration::from_secs(90)).await;
    let after = poker.snapshot().await?;
    assert_eq!(after.view, terminal.view);
    assert_eq!(after.revision, terminal.revision);
    assert!(
        after
            .view
            .seats
            .iter()
            .any(|seat| seat.player_id == all_in && seat.status == SeatStatus::AllIn)
    );
    assert_eq!(after.view.showdown_reveals.len(), 3);
    assert_eq!(after.view.board.len(), 5);
    drop(poker.settlements.recv().await.ok_or(ActorError::Closed)?);
    tokio::time::resume();
    poker.close().await?;
    fixture.close().await
}
