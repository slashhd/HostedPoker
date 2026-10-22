use super::database::TemporaryDatabase;
use openholdem_backend::{
    auth::{
        AuthError, AuthMutation, AuthRuntime, AuthService, DisplayName, Mutation, MutationProof,
        Password, RequestPolicy, SessionToken, SystemClock, TransportSecurity, Username,
    },
    db::Database,
    ws::{
        RoomIdentity,
        admission::{AdmissionContext, CreateRoom, JoinRoom, JoinTarget},
        registry::RoomRegistry,
        settings::{RoomSettings, RoomSettingsInput},
    },
};
use std::{
    net::{IpAddr, Ipv4Addr},
    sync::Arc,
};

pub type TestResult = Result<(), Box<dyn std::error::Error>>;
const ORIGIN: &str = "https://poker.example";

pub struct Fixture {
    pub registry: RoomRegistry,
    pub service: AuthService,
    pub runtime: AuthRuntime,
    pub database: Database,
    pub _disk: TemporaryDatabase,
    next_ip: u32,
}

pub fn address(value: u32) -> IpAddr {
    IpAddr::V4(Ipv4Addr::from(value + 1))
}

impl Fixture {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        Self::with_clock(Arc::new(SystemClock)).await
    }

    pub async fn with_clock(
        clock: Arc<dyn openholdem_backend::auth::Clock>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let disk = TemporaryDatabase::new()?;
        let database = Database::open(&disk.path()).await?;
        let (service, runtime) = AuthRuntime::start(
            &database,
            RequestPolicy::new(ORIGIN, TransportSecurity::Https)?,
            clock,
        )
        .await?;
        let registry = RoomRegistry::new(database.clone(), service.clone());
        Ok(Self {
            registry,
            service,
            runtime,
            database,
            _disk: disk,
            next_ip: 1,
        })
    }

    pub fn context(&self, token: &SessionToken) -> AdmissionContext {
        AdmissionContext {
            token: token.clone(),
            address: address(self.next_ip),
        }
    }

    pub async fn guest(&mut self) -> Result<SessionToken, Box<dyn std::error::Error>> {
        self.identity(Mutation::Guest).await
    }

    pub async fn register(
        &mut self,
        name: &str,
    ) -> Result<SessionToken, Box<dyn std::error::Error>> {
        self.identity(Mutation::Register {
            username: Username::parse(name)?,
            display_name: DisplayName::parse(name)?,
            password: Password::account("account password")?,
        })
        .await
    }

    async fn identity(
        &mut self,
        mutation: Mutation,
    ) -> Result<SessionToken, Box<dyn std::error::Error>> {
        let address = address(self.next_ip);
        self.next_ip += 1;
        let bootstrap = self.service.session(None, address).await?;
        let token = bootstrap.token;
        let session = self
            .service
            .mutate(AuthMutation {
                proof: MutationProof::new(
                    token.clone(),
                    [ORIGIN, "application/json", token.csrf().expose()],
                )?,
                mutation,
                address,
            })
            .await?;
        Ok(session.token)
    }

    pub async fn close(&mut self) -> TestResult {
        self.runtime.shutdown().await?;
        self.database.pool().close().await;
        Ok(())
    }
}

pub fn creation(name: &str, seats: u32) -> Result<CreateRoom, Box<dyn std::error::Error>> {
    let mut input = RoomSettingsInput::defaults(name)?;
    input.seats = seats;
    Ok(CreateRoom {
        settings: RoomSettings::parse(input)?,
        password: None,
    })
}

pub const fn join(identity: RoomIdentity) -> JoinRoom {
    JoinRoom {
        target: JoinTarget::Room(identity),
        password: None,
        buy_in: None,
    }
}

pub fn logout(token: &SessionToken) -> Result<AuthMutation, AuthError> {
    Ok(AuthMutation {
        proof: MutationProof::new(
            token.clone(),
            [ORIGIN, "application/json", token.csrf().expose()],
        )?,
        mutation: Mutation::Logout,
        address: address(0),
    })
}
