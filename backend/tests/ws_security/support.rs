use super::rooms::{self, Fixture, TestResult};
use openholdem_backend::{
    api::{ApiState, router},
    auth::{RequestPolicy, SessionToken, TransportSecurity},
    ws::{
        RoomHandle, RoomIdentity,
        actor::RoomActor,
        clock::TokioClock,
        commands::ActorError,
        handler::{self, WsState},
        mailbox::ActorHandle,
        nlhe::NlheGame,
        nlhe_transport::NlheTransport,
        settlement_port::SettlementRequest,
    },
};
use std::{
    net::SocketAddr,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};
use tokio::{net::TcpStream, sync::mpsc, task::JoinHandle};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream,
    tungstenite::{client::IntoClientRequest, http::Request},
};

#[path = "wire.rs"]
mod wire;
pub use wire::{action, closed, hello, receive, subscribe, update};

pub type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub const ORIGIN: &str = "https://poker.example";
pub const COMMAND: &str = "00000000-0000-0000-0000-000000000001";

#[derive(Debug)]
pub struct Clock(pub AtomicU64);
impl openholdem_backend::auth::Clock for Clock {
    fn now(
        &self,
    ) -> std::result::Result<openholdem_backend::auth::Timestamp, openholdem_backend::auth::AuthError>
    {
        openholdem_backend::auth::Timestamp::new(self.0.load(Ordering::SeqCst))
    }
}

pub struct Harness {
    pub fixture: Fixture,
    pub tokens: [SessionToken; 2],
    pub members: [RoomHandle; 2],
    pub actor: ActorHandle<NlheGame>,
    pub settlements: mpsc::Receiver<SettlementRequest>,
    pub address: SocketAddr,
    pub clock: Arc<Clock>,
    server: JoinHandle<std::io::Result<()>>,
    task: JoinHandle<std::result::Result<(), ActorError>>,
}

impl Harness {
    pub async fn new() -> Result<Self> {
        Self::listening("127.0.0.1:0").await
    }

    pub async fn listening(address: &str) -> Result<Self> {
        let mut fixture = Fixture::new().await?;
        fixture.runtime.shutdown().await?;
        let clock = Arc::new(Clock(AtomicU64::new(1_000_000)));
        (fixture.service, fixture.runtime) = openholdem_backend::auth::AuthRuntime::start(
            &fixture.database,
            RequestPolicy::new(ORIGIN, TransportSecurity::Https)?,
            clock.clone(),
        )
        .await?;
        fixture.registry = openholdem_backend::ws::registry::RoomRegistry::new(
            fixture.database.clone(),
            fixture.service.clone(),
        );
        let owner = fixture.register("SocketOwner").await?;
        let guest = fixture.guest().await?;
        let tokens = [owner, guest];
        let creation = rooms::creation("Sockets", 6)?;
        let room = fixture
            .registry
            .create(fixture.context(&tokens[0]), creation)
            .await?;
        let guest = fixture
            .registry
            .join(
                fixture.context(&tokens[1]),
                rooms::join(room.handle.identity()),
            )
            .await?;
        let members = [room.handle, guest.handle];
        let (mut room, actor, settlements) = RoomActor::attach(
            &members[0],
            |settings, grants| NlheGame::new(settings, grants, Vec::new()),
            Arc::new(TokioClock),
        )?;
        room.enable_transport::<NlheTransport>(&actor)?;
        let task = tokio::spawn(room.run());
        let policy = RequestPolicy::new(ORIGIN, TransportSecurity::Https)?;
        let app = router(ApiState::new(
            fixture.service.clone(),
            fixture.database.clone(),
            policy.clone(),
        ))
        .merge(handler::router(WsState::new(
            fixture.service.clone(),
            fixture.registry.clone(),
            policy,
        )));
        let listener = tokio::net::TcpSocket::new_v4()?;
        listener.set_send_buffer_size(4096)?;
        listener.bind(address.parse()?)?;
        let listener = listener.listen(1024)?;
        let address = listener.local_addr()?;
        let server = tokio::spawn(async move {
            axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await
        });
        Ok(Self {
            fixture,
            tokens,
            members,
            actor,
            settlements,
            address,
            clock,
            server,
            task,
        })
    }

    pub fn identity(&self) -> RoomIdentity {
        self.members[0].identity()
    }

    pub fn request(&self, index: usize) -> Result<Request<()>> {
        let token = self.tokens.get(index).ok_or("token index")?;
        let mut request = format!("ws://{}/ws", self.address).into_client_request()?;
        request.headers_mut().insert("origin", ORIGIN.parse()?);
        request
            .headers_mut()
            .insert("sec-websocket-protocol", "openholdem.v1".parse()?);
        request.headers_mut().insert(
            "cookie",
            format!("__Host-openholdem={}", token.expose()).parse()?,
        );
        Ok(request)
    }

    pub async fn connect(&self, index: usize) -> Result<Socket> {
        let request = self.request(index)?;
        let (socket, response) = tokio_tungstenite::connect_async(request).await?;
        assert_eq!(response.status(), 101);
        assert_eq!(
            response
                .headers()
                .get("sec-websocket-protocol")
                .ok_or("protocol")?,
            "openholdem.v1"
        );
        assert!(response.headers().get("sec-websocket-extensions").is_none());
        Ok(socket)
    }

    pub async fn slow(&self) -> Result<Socket> {
        let socket = tokio::net::TcpSocket::new_v4()?;
        socket.set_recv_buffer_size(1024)?;
        let stream = socket.connect(self.address).await?;
        let request = self.request(0)?;
        let (socket, _) =
            tokio_tungstenite::client_async(request, MaybeTlsStream::Plain(stream)).await?;
        Ok(socket)
    }

    pub async fn close(&mut self) -> TestResult {
        self.task.abort();
        assert!(
            (&mut self.task)
                .await
                .is_err_and(|error| error.is_cancelled())
        );
        self.server.abort();
        assert!(
            (&mut self.server)
                .await
                .is_err_and(|error| error.is_cancelled())
        );
        self.fixture.close().await
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        self.server.abort();
        self.task.abort();
    }
}
