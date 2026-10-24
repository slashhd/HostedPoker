use super::{rooms, support::Table};
use futures_util::SinkExt;
use openholdem_backend::{
    auth::{RequestPolicy, TransportSecurity},
    protocol::{dto::views::RoomSnapshot, events::ServerMessage},
    ws::handler::{self, WsState},
};
use serde_json::json;
use std::{net::SocketAddr, time::Duration};
use tokio_tungstenite::tungstenite::Message;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
#[path = "departure_scenario.rs"]
mod scenario;
#[path = "../../examples/support/admin_socket.rs"]
mod socket;

fn require(condition: bool, message: &'static str) -> Result {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

pub async fn exercise(fixture: &rooms::Fixture, table: &mut Table) -> Result {
    let policy = RequestPolicy::new("https://poker.example", TransportSecurity::Https)?;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let app = handler::router(WsState::new(
        fixture.service.clone(),
        fixture.registry.clone(),
        policy,
    ));
    let (stop, stopped) = tokio::sync::oneshot::channel();
    let mut server = tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .with_graceful_shutdown(async {
            match stopped.await {
                Ok(()) | Err(_) => {}
            }
        })
        .await
    });
    let mut sockets = Vec::new();
    let result = tokio::time::timeout(Duration::from_secs(15), async {
        for index in [2, 3] {
            let connected = socket::connect(address, table.token(index)?).await?;
            sockets.push(connected);
            let observed = subscribe(sockets.last_mut().ok_or("socket")?, table).await?;
            require(observed.seats.len() == 4, "initial roster")?;
        }
        scenario::exercise(fixture, table, &mut sockets).await
    })
    .await
    .map_err(|error| error.to_string())
    .and_then(|result| result.map_err(|error| error.to_string()));
    let mut cleanup: std::result::Result<(), String> = Ok(());
    for socket in &mut sockets {
        if let Err(error) = socket.close(None).await {
            cleanup = Err(error.to_string());
        }
    }
    drop(sockets);
    if stop.send(()).is_err() {
        cleanup = Err("server shutdown receiver closed".to_owned());
    }
    let joined = match tokio::time::timeout(Duration::from_secs(5), &mut server).await {
        Ok(joined) => joined,
        Err(error) => {
            server.abort();
            match server.await {
                Err(cancelled) if cancelled.is_cancelled() => {}
                Err(failed) => cleanup = Err(failed.to_string()),
                Ok(result) => result?,
            }
            cleanup?;
            return Err(error.into());
        }
    };
    cleanup?;
    joined??;
    result?;
    println!("remaining-player authenticated WS observers closed; HTTP/WS server joined");
    Ok(())
}

async fn subscribe(socket: &mut socket::Socket, table: &Table) -> Result<RoomSnapshot> {
    let identity = table.member(0)?.identity();
    socket.send(Message::Text(json!({"type":"subscribe_room","protocolVersion":1,"commandId":"00000000-0000-0000-0000-000000000002","roomId":identity.room_id.to_string(),"incarnationId":identity.incarnation_id.to_string()}).to_string().into())).await?;
    let ServerMessage::RoomSnapshot { snapshot, .. } = socket::receive(socket).await? else {
        return Err("subscription snapshot".into());
    };
    require(
        matches!(
            socket::receive(socket).await?,
            ServerMessage::CommandResult { .. }
        ),
        "subscription result",
    )?;
    Ok(snapshot)
}
