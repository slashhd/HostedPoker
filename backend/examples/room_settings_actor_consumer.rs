//! Handle-driven settings mutation observed through a real authenticated room WS.

#[path = "../tests/support/database.rs"]
mod database;
#[path = "../tests/support/rooms.rs"]
#[expect(dead_code, reason = "shared fixture also supports registered accounts")]
mod rooms;
#[path = "support/settings_scenario.rs"]
mod scenario;
#[path = "support/admin_socket.rs"]
#[expect(
    dead_code,
    reason = "this consumer reads complete snapshots, not phase alone"
)]
mod wire;

use futures_util::SinkExt;
use openholdem_backend::{
    auth::{RequestPolicy, TransportSecurity},
    protocol::events::ServerMessage,
    ws::{
        actor::RoomActor,
        clock::TokioClock,
        handler::{self, WsState},
        nlhe::NlheGame,
        nlhe_transport::NlheTransport,
    },
};
use serde_json::json;
use std::{net::SocketAddr, sync::Arc, time::Duration};
use tokio_tungstenite::tungstenite::Message;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

#[tokio::main]
async fn main() -> Result {
    let mut fixture = rooms::Fixture::new().await?;
    let token = fixture.guest().await?;
    let owner = fixture
        .registry
        .create(fixture.context(&token), rooms::creation("Before", 6)?)
        .await?
        .handle;
    let (mut actor, handle, settlements) = RoomActor::attach(
        &owner,
        |settings, grants| NlheGame::new(settings, grants, None),
        Arc::new(TokioClock),
    )?;
    actor.enable_transport::<NlheTransport>(&handle)?;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let policy = RequestPolicy::new("https://poker.example", TransportSecurity::Https)?;
    let app = handler::router(WsState::new(
        fixture.service.clone(),
        fixture.registry.clone(),
        policy,
    ));
    let actor_task = tokio::spawn(actor.run());
    let server = tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
    });
    let mut socket = None;
    let result = tokio::time::timeout(Duration::from_secs(20), async {
        socket = Some(wire::connect(address, &token).await?);
        let socket = socket.as_mut().ok_or("connected socket")?;
        socket
            .send(Message::Text(
                json!({
                    "type":"subscribe_room", "protocolVersion":1,
                    "commandId":"00000000-0000-0000-0000-000000000002",
                    "roomId":owner.identity().room_id.to_string(),
                    "incarnationId":owner.identity().incarnation_id.to_string()
                })
                .to_string()
                .into(),
            ))
            .await?;
        require(
            matches!(
                wire::receive(socket).await?,
                ServerMessage::RoomSnapshot { .. }
            ),
            "initial snapshot",
        )?;
        require(
            matches!(
                wire::receive(socket).await?,
                ServerMessage::CommandResult { .. }
            ),
            "subscription acknowledgement",
        )?;
        scenario::Table {
            owner: &owner,
            handle: &handle,
        }
        .exercise(&mut fixture, socket)
        .await
    })
    .await;
    let socket_closed: Result = match socket {
        Some(mut socket) => socket.close(None).await.map_err(Into::into),
        None => Ok(()),
    };
    server.abort();
    let server_joined = server.await.is_err_and(|error| error.is_cancelled());
    actor_task.abort();
    let actor_joined = actor_task.await.is_err_and(|error| error.is_cancelled());
    let seat_released = owner.seat().is_err();
    let fixture_closed = fixture.close().await;
    drop(settlements);
    drop(handle);
    drop(owner);
    drop(fixture);
    println!(
        "cleanup: socket closed={}, server joined cancelled={server_joined}, actor joined cancelled={actor_joined}, seat released={seat_released}, auth stopped and DB pool closed={}; temporary fixture dropped",
        socket_closed.is_ok(),
        fixture_closed.is_ok()
    );
    socket_closed?;
    fixture_closed?;
    require(
        server_joined && actor_joined && seat_released,
        "owned lifecycle teardown",
    )?;
    result??;
    println!(
        "public ActorHandle settings replacement: authenticated WS settings/grant/admin/phase and public lobby agree; denied edit unchanged; new admission, 15s deadline and 25/50 blind debits verified; wire UpdateSettings remains disabled"
    );
    Ok(())
}

fn require(condition: bool, label: &str) -> Result {
    if condition {
        Ok(())
    } else {
        Err(std::io::Error::other(label).into())
    }
}
