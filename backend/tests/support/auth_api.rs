use axum::{
    Router,
    body::{Body, to_bytes},
    extract::ConnectInfo,
    http::Request,
};
use openholdem_backend::{
    api::{ApiState, router},
    auth::{
        AuthError, AuthRuntime, AuthService, Clock, RequestPolicy, Timestamp, TransportSecurity,
    },
    db::Database,
};
use serde_json::{Value, json};
use std::{
    net::SocketAddr,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};
use tower::ServiceExt;
#[path = "database.rs"]
mod database;
pub type TestResult = Result<(), Box<dyn std::error::Error>>;
pub const ORIGIN: &str = "https://poker.example";

#[derive(Debug)]
pub struct TestClock(pub AtomicU64);
impl Clock for TestClock {
    fn now(&self) -> Result<Timestamp, AuthError> {
        Timestamp::new(self.0.load(Ordering::SeqCst))
    }
}
pub struct Fixture {
    pub app: Router,
    pub service: AuthService,
    pub database: Database,
    pub clock: Arc<TestClock>,
    runtime: AuthRuntime,
    _disk: database::TemporaryDatabase,
}
pub struct Reply {
    pub status: u16,
    pub body: Value,
    pub cookie: String,
}
impl Reply {
    pub fn field(&self, path: &str) -> Result<&Value, Box<dyn std::error::Error>> {
        self.body
            .pointer(path)
            .ok_or_else(|| format!("missing response field {path}").into())
    }
    pub fn token(&self) -> Result<&str, Box<dyn std::error::Error>> {
        Ok(self.cookie.split_once('=').ok_or("cookie")?.1)
    }
}
impl Fixture {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let disk = database::TemporaryDatabase::new()?;
        let database = Database::open(&disk.path()).await?;
        let clock = Arc::new(TestClock(AtomicU64::new(1_000_000)));
        let policy = RequestPolicy::new(ORIGIN, TransportSecurity::Https)?;
        let (service, runtime) =
            AuthRuntime::start(&database, policy.clone(), clock.clone()).await?;
        let registry =
            openholdem_backend::ws::registry::RoomRegistry::new(database.clone(), service.clone());
        let app = router(ApiState::new(registry, policy));
        Ok(Self {
            app,
            service,
            database,
            clock,
            runtime,
            _disk: disk,
        })
    }
    pub async fn send(
        &self,
        mut request: Request<Body>,
    ) -> Result<Reply, Box<dyn std::error::Error>> {
        request
            .extensions_mut()
            .insert(ConnectInfo("127.0.0.1:50000".parse::<SocketAddr>()?));
        let response = self.app.clone().oneshot(request).await?;
        let status = response.status().as_u16();
        let cookie = response
            .headers()
            .get("set-cookie")
            .map(|value| value.to_str())
            .transpose()?
            .unwrap_or("")
            .split(';')
            .next()
            .unwrap_or("")
            .to_owned();
        assert_eq!(
            response.headers().get("cache-control").ok_or("cache")?,
            "no-store"
        );
        let body = serde_json::from_slice(&to_bytes(response.into_body(), 65536).await?)?;
        Ok(Reply {
            status,
            body,
            cookie,
        })
    }
    pub async fn get(
        &self,
        path: &str,
        session: Option<&Reply>,
    ) -> Result<Reply, Box<dyn std::error::Error>> {
        let mut request = Request::builder().uri(path);
        if let Some(session) = session {
            request = request.header("cookie", &session.cookie);
        }
        self.send(request.body(Body::empty())?).await
    }
    #[expect(
        clippy::too_many_arguments,
        reason = "HTTP fixture independently selects route, browser session and request payload"
    )]
    pub async fn post(
        &self,
        path: &str,
        session: &Reply,
        body: Value,
    ) -> Result<Reply, Box<dyn std::error::Error>> {
        let csrf = session.field("/csrfToken")?.as_str().ok_or("csrf")?;
        self.send(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/auth/{path}"))
                .header("cookie", &session.cookie)
                .header("origin", ORIGIN)
                .header("content-type", "application/json")
                .header("x-csrf-token", csrf)
                .body(Body::from(serde_json::to_vec(&body)?))?,
        )
        .await
    }
    pub async fn close(&mut self) -> TestResult {
        self.runtime.shutdown().await?;
        self.database.pool().close().await;
        Ok(())
    }
}
pub fn register() -> Value {
    json!({"type":"register","protocolVersion":1,"username":"Alice_01","displayName":"Alice <&>","password":"correct horse battery"})
}
pub fn login() -> Value {
    json!({"type":"login","protocolVersion":1,"username":"ALICE_01","password":"correct horse battery"})
}
pub fn guest() -> Value {
    json!({"type":"guest","protocolVersion":1})
}
