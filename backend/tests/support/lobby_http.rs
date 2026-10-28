#[path = "http_server.rs"]
mod server;

use super::rooms::Fixture;
use openholdem_backend::{
    auth::SessionToken,
    protocol::dto::{rest::RestResponse, views::LobbySnapshot},
    ws::runtime::RoomService,
};
use std::ops::{Deref, DerefMut};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub struct Http {
    server: server::Http,
    pub rooms: RoomService,
}

pub struct Reply {
    pub status: u16,
    pub body: RestResponse,
    pub raw: String,
}

impl Reply {
    pub fn snapshot(self) -> Result<LobbySnapshot> {
        server::snapshot(self.status, self.body)
    }

    fn parse((status, raw): (u16, String)) -> Result<Self> {
        Ok(Self {
            status,
            body: serde_json::from_str(&raw)?,
            raw,
        })
    }
}

impl Http {
    pub async fn new() -> Result<Self> {
        let fixture = Fixture::new().await?;
        Self::with_fixture(fixture).await
    }

    pub async fn with_fixture(fixture: Fixture) -> Result<Self> {
        let (server, rooms) = server::Http::start(fixture).await?;
        Ok(Self { server, rooms })
    }

    pub async fn get(&self, token: Option<&SessionToken>, path: &str) -> Result<Reply> {
        Reply::parse(self.server.get(token, path).await?)
    }

    pub async fn request(&self, request: &str) -> Result<Reply> {
        Reply::parse(self.server.request(request).await?)
    }

    pub async fn post(&self, token: &SessionToken, payload: (&str, &str)) -> Result<Reply> {
        let (path, body) = payload;
        self.request(&format!("POST {path} HTTP/1.1\r\nHost: localhost\r\nCookie: __Host-openholdem={}\r\nOrigin: https://poker.example\r\nContent-Type: application/json\r\nX-CSRF-Token: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", token.expose(), token.csrf().expose(), body.len())).await
    }
}

impl Deref for Http {
    type Target = server::Http;

    fn deref(&self) -> &Self::Target {
        &self.server
    }
}

impl DerefMut for Http {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.server
    }
}
