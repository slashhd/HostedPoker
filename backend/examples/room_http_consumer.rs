//! Independent TCP consumer of the composed room HTTP adapter and actor runtime.

#[path = "../tests/support/database.rs"]
mod database;
#[path = "support/lobby_socket.rs"]
mod lobby_socket;

use openholdem_backend::{
    api::{self, ApiState},
    auth::{
        AuthMutation, AuthRuntime, AuthService, Mutation, MutationProof, RequestPolicy,
        SessionToken, SystemClock, TransportSecurity,
    },
    db::Database,
    protocol::dto::rest::RestResponse,
    ws::{
        admission::{AdmissionContext, JoinRoom, JoinTarget},
        registry::RoomRegistry,
        runtime::RoomRuntime,
    },
};
use serde_json::json;
use std::{net::SocketAddr, sync::Arc, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

#[tokio::main]
async fn main() -> Result {
    let disk = database::TemporaryDatabase::new()?;
    let database = Database::open(&disk.path()).await?;
    let policy = RequestPolicy::new("https://poker.example", TransportSecurity::Https)?;
    let (auth, mut auth_owner) =
        AuthRuntime::start(&database, policy.clone(), Arc::new(SystemClock)).await?;
    let (rooms, mut owner, app) = {
        let registry = RoomRegistry::new(database.clone(), auth.clone());
        let (rooms, owner) = RoomRuntime::start(registry.clone());
        let ws =
            openholdem_backend::ws::handler::router(openholdem_backend::ws::handler::WsState::new(
                auth.clone(),
                registry.clone(),
                policy.clone(),
            ));
        let state = ApiState::new(registry.clone(), policy);
        drop(registry);
        let app = api::router(state.clone())
            .merge(api::room_mutations::router(state.clone(), rooms.clone()))
            .merge(ws);
        drop(state);
        (rooms, owner, app)
    };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let server = tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
    });
    let creator = guest(&auth, address).await?;
    let reader = guest(&auth, address).await?;
    let guest = guest(&auth, address).await?;
    let mut socket = lobby_socket::connect(address, &reader).await?;
    let create = json!({"type":"create_room","protocolVersion":1,"commandId":"00000000-0000-0000-0000-000000000001","password":null,
        "settings":{"name":"TCP proof","seats":2,"smallBlind":"10","bigBlind":"20","startingStack":"2000","minBuyIn":"1000","maxBuyIn":"10000","timer":{"type":"seconds30"},"chipMode":{"type":"automatic"},"visualsEnabled":true}}).to_string();
    let (status, created) = exchange(
        address,
        &mutation(
            &creator,
            ("/api/v1/rooms", &create),
            creator.csrf().expose(),
        ),
    )
    .await?;
    assert_eq!(status, 200);
    let room_id = match created {
        RestResponse::JoinedRoom { room_id, .. } => room_id.0,
        other => return Err(format!("creation rejected: {other:?}").into()),
    };
    lobby_socket::count(&mut socket, 1).await?;
    let join = json!({"type":"join_room","protocolVersion":1,"commandId":"00000000-0000-0000-0000-000000000002","roomId":room_id.to_string(),"password":null,"buyIn":"2000"}).to_string();
    let path = format!("/api/v1/rooms/{room_id}/join");
    assert_eq!(
        exchange(address, &mutation(&guest, (&path, &join), "forged"))
            .await?
            .0,
        403
    );
    assert_eq!(
        exchange(
            address,
            &mutation(&guest, (&path, &join), guest.csrf().expose())
        )
        .await?
        .0,
        200
    );
    lobby_socket::count(&mut socket, 2).await?;
    let admitted = rooms
        .join(
            AdmissionContext {
                token: guest.clone(),
                address: address.ip(),
            },
            JoinRoom {
                target: JoinTarget::Id(room_id),
                password: None,
                buy_in: None,
            },
        )
        .await?;
    assert!(!admitted.granted);
    assert_eq!(admitted.handle.occupancy()?.1.value(), 4000);
    discovery(address, &guest).await?;
    println!(
        "process {}: real TCP create=200, forged-CSRF join=403, ID join=200; same unseated WS received empty snapshot+ack, live seats=1 then2; actor total=4000, repeated grant=false",
        std::process::id()
    );
    socket.close(None).await?;
    server.abort();
    assert!(server.await.is_err_and(|error| error.is_cancelled()));
    assert!(owner.shutdown().await?.is_empty());
    auth_owner.shutdown().await?;
    database.pool().close().await;
    Ok(())
}

async fn discovery(address: SocketAddr, token: &SessionToken) -> Result {
    let (_, discovered) = exchange(address, &format!("GET /api/v1/rooms HTTP/1.1\r\nHost: localhost\r\nCookie: __Host-openholdem={}\r\nConnection: close\r\n\r\n", token.expose())).await?;
    match discovered {
        RestResponse::Rooms { snapshot, .. } => assert_eq!(
            u32::from(snapshot.rooms.first().ok_or("summary")?.occupied_seats),
            2
        ),
        other => return Err(format!("discovery rejected: {other:?}").into()),
    }
    Ok(())
}

async fn guest(auth: &AuthService, address: SocketAddr) -> Result<SessionToken> {
    let token = auth.session(None, address.ip()).await?.token;
    Ok(auth
        .mutate(AuthMutation {
            proof: MutationProof::new(
                token.clone(),
                [
                    "https://poker.example",
                    "application/json",
                    token.csrf().expose(),
                ],
            )?,
            mutation: Mutation::Guest,
            address: address.ip(),
        })
        .await?
        .token)
}

fn mutation(token: &SessionToken, payload: (&str, &str), csrf: &str) -> String {
    let (path, body) = payload;
    format!(
        "POST {path} HTTP/1.1\r\nHost: localhost\r\nCookie: __Host-openholdem={}\r\nOrigin: https://poker.example\r\nContent-Type: application/json\r\nX-CSRF-Token: {csrf}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        token.expose(),
        body.len()
    )
}

async fn exchange(address: SocketAddr, request: &str) -> Result<(u16, RestResponse)> {
    tokio::time::timeout(Duration::from_secs(10), async {
        let mut socket = TcpStream::connect(address).await?;
        socket.write_all(request.as_bytes()).await?;
        let mut bytes = Vec::new();
        socket.take(262_144).read_to_end(&mut bytes).await?;
        let response = String::from_utf8(bytes)?;
        let (headers, body) = response.split_once("\r\n\r\n").ok_or("response headers")?;
        let status = headers.split_whitespace().nth(1).ok_or("status")?.parse()?;
        assert!(
            headers
                .to_ascii_lowercase()
                .contains("cache-control: no-store")
        );
        Ok((status, serde_json::from_str(body)?))
    })
    .await?
}
