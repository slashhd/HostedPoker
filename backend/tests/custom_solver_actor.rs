//! Real custom actor lease lifetime, bank exchange and trusted receipt proof.

#[path = "support/database.rs"]
mod database;
#[path = "support/rooms.rs"]
#[expect(
    dead_code,
    reason = "shared fixture also supplies unrelated automatic/account helpers"
)]
mod rooms;

use openholdem_backend::{
    engine::{
        chips::{CirculatingCap, Denominations, SolverCache},
        ids::PlayerId,
        nlhe::{betting::Action, view::PlayerView},
    },
    ws::{
        RoomHandle,
        actor::RoomActor,
        admission::CreateRoom,
        clock::TokioClock,
        commands::{ActionContext, ActorError, Snapshot},
        mailbox::ActorHandle,
        nlhe::{NlheAction, NlheAdapter, NlheGame},
        settings::{RoomSettings, RoomSettingsInput},
        settlement_port::SettlementRequest,
    },
};
use std::{sync::Arc, time::Duration};
use tokio::sync::mpsc;

#[tokio::test]
async fn custom_actor_keeps_live_solver_through_churn_and_commits_exact_counts() -> rooms::TestResult
{
    tokio::time::timeout(Duration::from_secs(30), scenario()).await?
}

pub(crate) async fn scenario() -> rooms::TestResult {
    println!("custom actor proof process={}", std::process::id());
    let mut fixture = rooms::Fixture::new().await?;
    let key = Denominations::new(&[1, 3, 4])?;
    let (pool, lease) = tokio::task::spawn_blocking(move || {
        let mut pool = SolverCache::new(CirculatingCap::new(1_000_000)?);
        let lease = pool.lease(&key)?;
        Ok::<_, Box<dyn std::error::Error + Send + Sync>>((pool, lease))
    })
    .await?
    .map_err(|error| -> Box<dyn std::error::Error> { error })?;
    let members = custom_members(&mut fixture).await?;
    let (actor, handle, mut settlements) = RoomActor::attach(
        &members[0],
        move |settings, grants| NlheGame::new(settings, grants, Some(lease)),
        Arc::new(TokioClock),
    )?;
    let task = tokio::spawn(actor.run());
    let initial = handle.snapshot::<NlheAdapter>(&members[0]).await?;
    for seat in &initial.view.seats {
        assert_eq!(
            seat.inventory.as_ref().ok_or("missing inventory")?.counts(),
            [0, 0, 500]
        );
    }
    handle.start(&members[0]).await?;
    let before = handle.snapshot::<NlheAdapter>(&members[0]).await?;
    let turn = before.turn.ok_or(ActorError::Stale)?;
    assert_inventory(&before.view, turn.player, (1990, [2, 0, 497]))?;
    let big_blind = before
        .view
        .seats
        .iter()
        .find(|seat| seat.player_id != turn.player)
        .ok_or("BB")?;
    assert_inventory(&before.view, big_blind.player_id, (1980, [0, 0, 495]))?;
    let caller = members
        .iter()
        .find(|member| {
            member
                .seat()
                .is_ok_and(|seat| seat.player_id == turn.player)
        })
        .ok_or("caller")?;
    let mut pool = tokio::task::spawn_blocking(move || {
        let mut pool = pool;
        for coin in 5..=13 {
            pool.table(&Denominations::new(&[1, coin])?)?;
        }
        assert!(!pool.contains(&Denominations::new(&[1, 3, 4])?));
        assert_eq!(pool.len(), 8);
        assert_eq!(pool.resident_count(), 9);
        Ok::<_, Box<dyn std::error::Error + Send + Sync>>(pool)
    })
    .await?
    .map_err(|error| -> Box<dyn std::error::Error> { error })?;

    handle
        .action::<NlheAdapter>(
            caller,
            (
                context(&before)?,
                NlheAction {
                    action: Action::Call,
                    selection: Some(vec![0, 0, 3]),
                },
            ),
        )
        .await?;

    let paid = handle.snapshot::<NlheAdapter>(&members[0]).await?;
    assert_inventory(&paid.view, turn.player, (1980, [4, 0, 494]))?;
    assert_eq!(
        paid.view
            .seats
            .iter()
            .map(|seat| seat.stack.value() + seat.hand_commitment.value())
            .sum::<u64>(),
        4000
    );
    let committed = settle(&handle, &members, &mut settlements).await?;
    for seat in &committed.view.seats {
        let expected = if seat.player_id == turn.player {
            (2020, [8, 0, 503])
        } else {
            (1980, [0, 0, 495])
        };
        assert_inventory(&committed.view, seat.player_id, expected)?;
    }
    assert!(committed.view.last_result.is_some());
    assert_eq!(pool.resident_count(), 9);
    task.abort();
    assert!(task.await.is_err_and(|error| error.is_cancelled()));
    assert_eq!(pool.resident_count(), 8);
    pool.table(&Denominations::new(&[1, 14])?)?;
    assert_eq!(pool.indexed_count(), 8);
    println!(
        "custom actor: admitted [0,0,500]; blinds [2,0,497]/[0,0,495]; overpay [4,0,494]; committed [8,0,503]/[0,0,495]; value=4000; live 9 -> 8 after actor drop"
    );
    drop((pool, handle, settlements, members));
    fixture.close().await
}

async fn custom_members(
    fixture: &mut rooms::Fixture,
) -> Result<[RoomHandle; 2], Box<dyn std::error::Error>> {
    let mut input = RoomSettingsInput::defaults("Custom lease proof")?;
    input.custom = Some(vec![(1, 0), (3, 0), (4, 500)]);
    let settings = RoomSettings::parse(input)?;
    assert!(NlheGame::new(&settings, &[], None).is_err());
    let owner = fixture.guest().await?;
    let guest = fixture.guest().await?;
    let room = fixture
        .registry
        .create(
            fixture.context(&owner),
            CreateRoom {
                hidden: false,
                settings,
                password: None,
            },
        )
        .await?;
    let joined = fixture
        .registry
        .join(fixture.context(&guest), rooms::join(room.handle.identity()))
        .await?;
    Ok([room.handle, joined.handle])
}

async fn settle(
    handle: &ActorHandle<NlheGame>,
    members: &[RoomHandle; 2],
    settlements: &mut mpsc::Receiver<SettlementRequest>,
) -> Result<Snapshot<PlayerView>, Box<dyn std::error::Error>> {
    let paid = handle.snapshot::<NlheAdapter>(&members[0]).await?;
    let folder_id = paid.turn.ok_or(ActorError::Stale)?.player;
    let folder = members
        .iter()
        .find(|member| member.seat().is_ok_and(|seat| seat.player_id == folder_id))
        .ok_or("folder")?;
    handle
        .action::<NlheAdapter>(
            folder,
            (
                context(&paid)?,
                NlheAction {
                    action: Action::Fold,
                    selection: None,
                },
            ),
        )
        .await?;
    let request = settlements.recv().await.ok_or(ActorError::Closed)?;
    let pending = handle.snapshot::<NlheAdapter>(&members[0]).await?;
    assert!(pending.settling && pending.view.last_result.is_none());
    assert_eq!(
        request
            .outcome()
            .results()
            .iter()
            .map(|result| result.end_stack().value())
            .sum::<u64>(),
        4000
    );
    let identity = request.outcome().identity();
    assert!(request.acknowledge(identity));
    Ok(tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let snapshot = handle.snapshot::<NlheAdapter>(&members[0]).await?;
            if !snapshot.settling {
                break Ok::<_, ActorError>(snapshot);
            }
        }
    })
    .await??)
}

fn assert_inventory(
    view: &PlayerView,
    player: PlayerId,
    expected: (u64, [u32; 3]),
) -> rooms::TestResult {
    let seat = view
        .seats
        .iter()
        .find(|seat| seat.player_id == player)
        .ok_or("seat")?;
    let inventory = seat.inventory.as_ref().ok_or("inventory")?;
    assert_eq!(seat.stack.value(), expected.0);
    assert_eq!(inventory.counts(), expected.1);
    assert_eq!(inventory.value(), seat.stack);
    Ok(())
}

fn context(snapshot: &Snapshot<PlayerView>) -> Result<ActionContext, ActorError> {
    let turn = snapshot.turn.ok_or(ActorError::Stale)?;
    Ok(ActionContext {
        room: snapshot.room,
        revision: snapshot.revision,
        hand: turn.hand,
        turn: turn.id,
    })
}
