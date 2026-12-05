use super::{RoomRuntime, RuntimeError, durable::CAPACITY, settings_wire_fixture::guest_at};
use crate::{
    auth::{
        AuthError, AuthRuntime, Clock, RequestPolicy, SystemClock, Timestamp, TransportSecurity,
        test_database::TemporaryDatabase,
    },
    db::{Database, persistence::PersistenceCoordinator},
    engine::nlhe::betting::Action,
    protocol::dto::views::Phase,
    ws::{
        RoomHandle,
        admission::{AdmissionContext, CreateRoom, JoinRoom, JoinTarget},
        commands::ActionContext,
        nlhe::{NlheAction, NlheAdapter},
        registry::RoomRegistry,
        runtime::{CreatedRoom, RoomService},
        settings::{RoomSettings, RoomSettingsInput},
    },
};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug)]
struct SettlementClock(AtomicU64);
impl Clock for SettlementClock {
    fn now(&self) -> std::result::Result<Timestamp, AuthError> {
        Timestamp::new(self.0.load(Ordering::SeqCst))
    }
}

#[tokio::test]
async fn failed_channel_submission_retains_exact_frozen_hand_through_retry_and_shutdown() -> Result
{
    for closed in [false, true] {
        let disk = TemporaryDatabase::new()?;
        let database = Database::open(&disk.path()).await?;
        let (auth, mut auth_owner) = AuthRuntime::start(
            &database,
            RequestPolicy::new("https://poker.example", TransportSecurity::Https)?,
            Arc::new(SystemClock),
        )
        .await?;
        let first = guest_at(&auth, "127.0.0.2".parse()?).await?;
        let second = guest_at(&auth, "127.0.0.3".parse()?).await?;
        let writer = PersistenceCoordinator::start(database.clone());
        let clock = Arc::new(SettlementClock(AtomicU64::new(1234)));
        let (service, mut runtime) = RoomRuntime::start_durable(
            RoomRegistry::new(database.clone(), auth),
            writer.client(),
            clock.clone(),
        );
        let (sender, ledger) = {
            let state = runtime.lock()?;
            let durable = state.durable.as_ref().ok_or("durable")?;
            let ports = (
                durable.sender.as_ref().ok_or("sender")?.clone(),
                Arc::clone(&durable.ledger),
            );
            drop(state);
            ports
        };
        let permits = sender.try_reserve_many(CAPACITY)?;
        if closed {
            ledger.lock().map_err(|_| "ledger")?.receiver.close();
        }
        let (created, guest) = finish_hand(&service, [first, second]).await?;
        let admin = &created.admission.handle;
        assert_eq!(
            created.actor.snapshot::<NlheAdapter>(admin).await?.phase,
            Phase::PersistenceFailed {}
        );
        let unresolved = ledger.lock().map_err(|_| "ledger")?.unresolved();
        let frozen = match unresolved {
            Err(RuntimeError::Unresolved(hands)) if hands.len() == 1 => {
                Arc::clone(hands.first().ok_or("frozen")?)
            }
            other => return Err(format!("missing pre-enqueue frozen hand: {other:?}").into()),
        };
        clock.0.store(u64::MAX, Ordering::SeqCst);
        assert!(created.actor.resume(admin).await.is_err());
        {
            let retained = ledger.lock().map_err(|_| "ledger")?;
            assert_eq!(retained.pending.len(), 1);
            assert!(Arc::ptr_eq(
                retained
                    .pending
                    .first()
                    .and_then(|pending| pending.frozen_hand.as_ref())
                    .ok_or("retained")?,
                &frozen
            ));
            drop(retained);
        }
        drop(permits);
        drop(sender);
        if closed {
            assert!(
                matches!(runtime.shutdown().await, Err(RuntimeError::Unresolved(hands)) if hands.len() == 1 && hands.first().is_some_and(|hand| Arc::ptr_eq(hand, &frozen)))
            );
        } else {
            created.actor.resume(admin).await?;
            assert!(runtime.shutdown().await?.is_empty());
        }
        let stored: Vec<i64> = sqlx::query_scalar("SELECT completed_at FROM completed_hands")
            .fetch_all(database.pool())
            .await?;
        assert_eq!(stored, if closed { vec![] } else { vec![1234] });
        drop((created, guest, service, runtime, ledger));
        writer.shutdown().await?;
        auth_owner.shutdown().await?;
        database.pool().close().await;
    }
    Ok(())
}

async fn finish_hand(
    service: &RoomService,
    tokens: [crate::auth::SessionToken; 2],
) -> Result<(CreatedRoom, RoomHandle)> {
    let [first, second] = tokens;
    let address = "127.0.0.2".parse()?;
    let context = |token| AdmissionContext { token, address };
    let created = service
        .create(
            context(first),
            CreateRoom {
                hidden: false,
                settings: RoomSettings::parse(RoomSettingsInput::defaults("Blocked enqueue")?)?,
                password: None,
            },
        )
        .await?;
    let admin = &created.admission.handle;
    let guest = service
        .join(
            context(second),
            JoinRoom {
                target: JoinTarget::Room(admin.identity()),
                password: None,
                buy_in: None,
            },
        )
        .await?
        .handle;
    created.actor.start(admin).await?;
    let snapshot = created.actor.snapshot::<NlheAdapter>(admin).await?;
    let turn = snapshot.turn.ok_or("turn")?;
    let folder = [admin, &guest]
        .into_iter()
        .find(|member| {
            member
                .seat()
                .is_ok_and(|seat| seat.player_id == turn.player)
        })
        .ok_or("folder")?;
    created
        .actor
        .action::<NlheAdapter>(
            folder,
            (
                ActionContext {
                    room: snapshot.room,
                    revision: snapshot.revision,
                    hand: turn.hand,
                    turn: turn.id,
                },
                NlheAction {
                    action: Action::Fold,
                    selection: None,
                },
            ),
        )
        .await?;
    Ok((created, guest))
}
