use crate::rooms::Fixture;
use openholdem_backend::{
    api::{ApiState, router},
    auth::{RequestPolicy, SessionToken, TransportSecurity},
    protocol::dto::{rest::RestResponse, views::LobbySnapshot},
    ws::{
        runtime::{RoomRuntime, RoomService},
        settlement_port::SettlementRequest,
    },
};
use std::{net::SocketAddr, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    task::JoinHandle,
};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub struct Http {
    pub fixture: Fixture,
    owner: RoomRuntime,
    pub address: SocketAddr,
    server: JoinHandle<std::io::Result<()>>,
}

pub fn snapshot(status: u16, body: RestResponse) -> Result<LobbySnapshot> {
    assert_eq!(status, 200);
    match body {
        RestResponse::Rooms { snapshot, .. } => Ok(snapshot),
        other => Err(format!("expected rooms, received {other:?}").into()),
    }
}

impl Http {
    pub async fn start(fixture: Fixture) -> Result<(Self, RoomService)> {
        Self::start_with_ws(
            fixture,
            openholdem_backend::ws::handler::WsState::with_rooms,
        )
        .await
    }

    pub async fn start_with_ws(
        fixture: Fixture,
        transport: fn(RoomService, RequestPolicy) -> openholdem_backend::ws::handler::WsState,
    ) -> Result<(Self, RoomService)> {
        let (rooms, owner) = RoomRuntime::start(fixture.registry.clone());
        let app = {
            let state = ApiState::new(
                fixture.registry.clone(),
                RequestPolicy::new("https://poker.example", TransportSecurity::Https)?,
            );
            router(state.clone())
                .merge(openholdem_backend::api::room_mutations::router(
                    state,
                    rooms.clone(),
                ))
                .merge(openholdem_backend::ws::handler::router(transport(
                    rooms.clone(),
                    RequestPolicy::new("https://poker.example", TransportSecurity::Https)?,
                )))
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
        Ok((
            Self {
                fixture,
                owner,
                address,
                server,
            },
            rooms,
        ))
    }

    pub async fn get(&self, token: Option<&SessionToken>, path: &str) -> Result<(u16, String)> {
        let cookie = token.map_or_else(String::new, |token| {
            format!("Cookie: __Host-openholdem={}\r\n", token.expose())
        });
        self.request(&format!(
            "GET {path} HTTP/1.1\r\nHost: {}\r\n{cookie}Connection: close\r\n\r\n",
            self.address
        ))
        .await
    }

    pub async fn request(&self, request: &str) -> Result<(u16, String)> {
        tokio::time::timeout(Duration::from_secs(10), async {
            let mut stream = TcpStream::connect(self.address).await?;
            stream.write_all(request.as_bytes()).await?;
            let mut bytes = Vec::new();
            stream.take(262_144).read_to_end(&mut bytes).await?;
            let response = String::from_utf8(bytes)?;
            let (headers, raw) = response.split_once("\r\n\r\n").ok_or("HTTP headers")?;
            let status = headers
                .split_whitespace()
                .nth(1)
                .ok_or("HTTP status")?
                .parse()?;
            let headers = headers.to_ascii_lowercase();
            assert!(headers.contains("cache-control: no-store\r\n"));
            assert!(headers.contains("content-type: application/json\r\n"));
            assert!(headers.contains("x-content-type-options: nosniff\r\n"));
            Ok((status, raw.to_owned()))
        })
        .await?
    }

    pub async fn close(&mut self) -> Result<()> {
        self.server.abort();
        assert!(
            (&mut self.server)
                .await
                .is_err_and(|error| error.is_cancelled())
        );
        assert!(self.retire_rooms().await?.is_empty());
        self.fixture.close().await
    }

    pub async fn retire_rooms(&mut self) -> Result<Vec<SettlementRequest>> {
        Ok(self.owner.shutdown().await?)
    }
}

impl Drop for Http {
    fn drop(&mut self) {
        self.server.abort();
    }
}
