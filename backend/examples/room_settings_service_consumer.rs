//! Native `RoomService` updates observed through authenticated room WS and HTTP discovery.
#[path = "../tests/runtime/fixture.rs"]
mod fixture;
#[path = "support/settings_service_scenario.rs"]
mod scenario;
#[path = "support/admin_socket.rs"]
#[expect(
    dead_code,
    reason = "this consumer checks full snapshots rather than phase alone"
)]
mod wire;

use openholdem_backend::{
    api::{self, ApiState},
    auth::{RequestPolicy, TransportSecurity},
    ws::handler::{self, WsState},
};
use std::{net::SocketAddr, time::Duration};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

#[tokio::main]
async fn main() -> Result {
    let mut fixture = fixture::Fixture::new().await?;
    let mut server = None;
    let mut socket = None;
    let mut probe = None;
    let result = tokio::time::timeout(Duration::from_secs(30), async {
        let token = fixture.guest().await?;
        probe = Some(token.clone());
        let request = fixture::creation("Service before")?;
        let created = fixture
            .rooms
            .create(fixture.context(&token), request)
            .await?;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?;
        let policy = RequestPolicy::new("https://poker.example", TransportSecurity::Https)?;
        let app = api::router(ApiState::new(fixture.registry.clone(), policy.clone())).merge(
            handler::router(WsState::new(
                fixture.auth.clone(),
                fixture.registry.clone(),
                policy,
            )),
        );
        server = Some(tokio::spawn(async move {
            axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await
        }));
        socket = Some(wire::connect(address, &token).await?);
        let socket = socket.as_mut().ok_or("connected socket")?;
        scenario::Table {
            created: &created,
            address,
            token: &token,
        }
        .exercise(&mut fixture, socket)
        .await
    })
    .await;
    let socket_closed: Result = match socket {
        Some(mut socket) => socket.close(None).await.map_err(Into::into),
        None => Ok(()),
    };
    let server_joined = match server {
        Some(server) => {
            server.abort();
            server.await.is_err_and(|error| error.is_cancelled())
        }
        None => true,
    };
    let rooms_stopped = fixture.owner.shutdown().await;
    let pending_count = rooms_stopped.as_ref().ok().map(Vec::len);
    let fixture_closed = fixture.close().await;
    let auth_stopped = match probe {
        Some(token) => fixture.auth.authenticate(token).await.is_err(),
        None => true,
    };
    drop(fixture);
    println!(
        "cleanup: socket closed={}, server joined={server_joined}, room runtime joined={}, pending outcomes={pending_count:?}, auth stopped/DB closed={}, auth rejects after shutdown={auth_stopped}; temporary fixture dropped",
        socket_closed.is_ok(),
        rooms_stopped.is_ok(),
        fixture_closed.is_ok()
    );
    let pending = rooms_stopped?;
    require(pending.is_empty(), "no unacknowledged fixture outcomes")?;
    drop(pending);
    socket_closed?;
    fixture_closed?;
    require(server_joined && auth_stopped, "owned teardown")?;
    result??;
    println!(
        "production RoomService: authenticated room WS and HTTP GET rooms agree; exact custom grant then numeric custom matching lease, fixed bounds/default admission/rejoin and denied edit verified; native mutation only, wire UpdateSettings disabled"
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
