//! Explicit next-hand eligibility through authenticated production transport.
#[path = "player_lifecycle/accounting.rs"]
mod accounting;
#[path = "support/database.rs"]
mod database;
#[path = "player_lifecycle/eligibility.rs"]
mod eligibility;
#[path = "player_lifecycle/fixture.rs"]
mod fixture;
#[path = "support/http_server.rs"]
mod http;
#[path = "player_lifecycle/leave.rs"]
mod leave;
#[path = "support/room_fixture.rs"]
mod rooms;
#[path = "../examples/support/socket_transport.rs"]
mod socket;
#[path = "support/departure_fixture.rs"]
mod support;

use futures_util::FutureExt;
use openholdem_backend::protocol::{
    dto::views::SeatStatus, errors::ProtocolError, events::ServerMessage,
};
use openholdem_backend::{
    auth::{AuthError, Timestamp},
    engine::nlhe::betting::Action,
    ws::{
        commands::ActionContext,
        nlhe::{NlheAction, NlheAdapter},
    },
};
use serde_json::json;
use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug)]
struct AuthClock(AtomicU64);
impl openholdem_backend::auth::Clock for AuthClock {
    fn now(&self) -> Result<Timestamp, AuthError> {
        Timestamp::new(self.0.load(Ordering::SeqCst))
    }
}

#[derive(Clone, Copy, Debug)]
enum Scenario {
    SitOut,
    SitIn,
    Current,
    Noncurrent,
    AllIn,
    Pending,
    Settings,
    Repeat,
    Close,
    Foreign,
    Expired,
    Failed,
}

async fn exercise(scenario: Scenario) -> rooms::TestResult {
    let mut fixture = fixture::Fixture::new(matches!(scenario, Scenario::Expired)).await?;
    let result = tokio::time::timeout(
        std::time::Duration::from_secs(60),
        AssertUnwindSafe(run(&mut fixture, scenario)).catch_unwind(),
    )
    .await;
    let result =
        result.map(|caught| caught.map(|result| result.map_err(|error| error.to_string())));
    let cleanup = fixture.close().await;
    drop(fixture);
    match result {
        Ok(Ok(result)) => {
            result?;
            cleanup?;
            println!(
                "Task21a {scenario:?}: authenticated WS verified; owned sockets/server/rooms/auth/database cleanup complete; no DB durability claim"
            );
            Ok(())
        }
        Ok(Err(payload)) => {
            drop(cleanup);
            std::panic::resume_unwind(payload)
        }
        Err(error) => {
            cleanup?;
            Err(error.into())
        }
    }
}

#[tokio::test]
async fn sit_out_excludes_member_when_next_manual_hand_starts() -> rooms::TestResult {
    exercise(Scenario::SitOut).await
}

#[tokio::test]
async fn explicit_sit_in_restores_member_when_future_hand_starts() -> rooms::TestResult {
    exercise(Scenario::SitIn).await
}
#[tokio::test]
async fn sit_out_preserves_exact_current_turn_when_another_member_is_acting() -> rooms::TestResult {
    exercise(Scenario::Noncurrent).await
}
#[tokio::test]
async fn sit_out_preserves_exact_current_turn_when_current_member_is_acting() -> rooms::TestResult {
    exercise(Scenario::Current).await
}
#[tokio::test]
async fn all_in_sit_out_preserves_pending_accounting_when_betting_completes() -> rooms::TestResult {
    exercise(Scenario::AllIn).await
}
#[tokio::test]
async fn sit_out_survives_exact_commit_when_current_hand_is_settling() -> rooms::TestResult {
    exercise(Scenario::Pending).await
}
#[tokio::test]
async fn settings_replacement_preserves_sit_out_when_sole_admin_is_waiting() -> rooms::TestResult {
    exercise(Scenario::Settings).await
}
#[tokio::test]
async fn repeated_sit_out_is_noop_when_state_already_matches() -> rooms::TestResult {
    exercise(Scenario::Repeat).await
}
#[tokio::test]
async fn sit_out_is_rejected_when_close_intent_was_already_accepted() -> rooms::TestResult {
    exercise(Scenario::Close).await
}
#[tokio::test]
async fn foreign_member_cannot_change_eligibility() -> rooms::TestResult {
    exercise(Scenario::Foreign).await
}
#[tokio::test]
async fn expired_member_cannot_change_eligibility() -> rooms::TestResult {
    exercise(Scenario::Expired).await
}
#[tokio::test]
async fn sit_out_is_permitted_when_persistence_failed() -> rooms::TestResult {
    exercise(Scenario::Failed).await
}

impl fixture::Fixture {
    async fn act(&self, action: Action) -> fixture::Result {
        let table = self.table.as_ref().ok_or("table")?;
        let snapshot = self.native().await?;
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
}

async fn settings(f: &mut fixture::Fixture) -> fixture::Result {
    f.setup(1).await?;
    f.command(0, json!({"type":"set_sit_out","sitOut":true}))
        .await?;
    let mut candidate = fixture::settings();
    *candidate.get_mut("startingStack").ok_or("stack")? = json!("4000");
    let (revision, _) = f
        .command(0, json!({"type":"update_settings","settings":candidate}))
        .await?;
    let after = f.snapshot(0).await?;
    assert_eq!(after.revision.0, revision);
    let seat = after.seats.first().ok_or("seat")?;
    assert_eq!(seat.status, SeatStatus::SittingOut {});
    assert_eq!(seat.stack.0.value(), 4000);
    assert!(seat.inventory.is_none());
    Ok(())
}

async fn run(f: &mut fixture::Fixture, scenario: Scenario) -> fixture::Result {
    use eligibility::{closed, pending, repeat, sit_in, sit_out, turn};
    match scenario {
        Scenario::SitOut => sit_out(f).await,
        Scenario::SitIn => sit_in(f).await,
        Scenario::Settings => settings(f).await,
        Scenario::Foreign => foreign(f).await,
        Scenario::Expired => expired(f).await,
        Scenario::Current | Scenario::Noncurrent => turn(f, scenario).await,
        Scenario::Pending | Scenario::AllIn | Scenario::Failed => pending(f, scenario).await,
        Scenario::Repeat => repeat(f).await,
        Scenario::Close => closed(f).await,
    }
}

async fn foreign(f: &mut fixture::Fixture) -> fixture::Result {
    f.setup(3).await?;
    let before = f.snapshot(0).await?;
    let token = f.http.fixture.guest().await?;
    f.sockets
        .push(socket::connect(f.http.address, &token).await?);
    f.send(3, json!({"type":"set_sit_out","sitOut":true}))
        .await?;
    assert!(matches!(
        fixture::receive(f.sockets.get_mut(3).ok_or("socket")?).await?,
        ServerMessage::Error {
            error: ProtocolError::Forbidden {},
            ..
        }
    ));
    assert_eq!(f.snapshot(0).await?.seats, before.seats);
    Ok(())
}

async fn expired(f: &mut fixture::Fixture) -> fixture::Result {
    let aged = f.http.fixture.guest().await?;
    f.clock.0.store(1_003_600, Ordering::SeqCst);
    f.setup_native(2).await?;
    let identity = f.identity()?;
    let member = f
        .http
        .fixture
        .registry
        .join(f.http.fixture.context(&aged), rooms::join(identity))
        .await?
        .handle;
    f.sockets
        .push(socket::connect(f.http.address, &aged).await?);
    f.command(2, json!({"type":"subscribe_room"})).await?;
    let before = f.native().await?;
    f.clock.0.store(1_086_401, Ordering::SeqCst);
    assert!(f.http.fixture.service.authenticate(aged).await.is_err());
    match f.send(2, json!({"type":"set_sit_out","sitOut":true})).await {
        Ok(_) => {}
        Err(error) => assert!(matches!(
            error.downcast_ref::<tokio_tungstenite::tungstenite::Error>(),
            Some(
                tokio_tungstenite::tungstenite::Error::Io(_)
                    | tokio_tungstenite::tungstenite::Error::AlreadyClosed
                    | tokio_tungstenite::tungstenite::Error::ConnectionClosed
            )
        )),
    }
    let table = f.table.as_ref().ok_or("table")?;
    assert!(table.handle.snapshot::<NlheAdapter>(&member).await.is_err());
    let after = f.native().await?;
    assert_eq!(after.view, before.view);
    assert_eq!(after.revision, before.revision);
    Ok(())
}
