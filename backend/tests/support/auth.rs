use openholdem_backend::{
    auth::{
        AuthError, AuthMutation, AuthRuntime, AuthService, Clock, DisplayName, Mutation,
        MutationProof, Password, RequestPolicy, SessionToken, Timestamp, TransportSecurity,
        Username,
    },
    db::Database,
};
use std::{
    net::{IpAddr, Ipv4Addr},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

#[path = "database.rs"]
mod database;
pub type TestResult = Result<(), Box<dyn std::error::Error>>;
pub const ORIGIN: &str = "https://poker.example";
pub const IP: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

#[derive(Debug)]
pub struct TestClock(pub AtomicU64);
impl Clock for TestClock {
    fn now(&self) -> Result<Timestamp, AuthError> {
        Timestamp::new(self.0.load(Ordering::SeqCst))
    }
}
impl TestClock {
    pub fn advance(&self, seconds: u64) {
        self.0.fetch_add(seconds, Ordering::SeqCst);
    }
}

pub struct Fixture {
    pub database: Database,
    pub clock: Arc<TestClock>,
    pub service: AuthService,
    pub runtime: AuthRuntime,
    pub disk: database::TemporaryDatabase,
}

impl Fixture {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let disk = database::TemporaryDatabase::new()?;
        let database = Database::open(&disk.path()).await?;
        let clock = Arc::new(TestClock(AtomicU64::new(1_000_000)));
        let (service, runtime) = AuthRuntime::start(&database, policy()?, clock.clone()).await?;
        Ok(Self {
            database,
            clock,
            service,
            runtime,
            disk,
        })
    }

    pub async fn close(&mut self) -> TestResult {
        self.runtime.shutdown().await?;
        self.database.pool().close().await;
        Ok(())
    }
}

pub fn policy() -> Result<RequestPolicy, AuthError> {
    RequestPolicy::new(ORIGIN, TransportSecurity::Https)
}

pub fn request(token: &SessionToken, mutation: Mutation) -> Result<AuthMutation, AuthError> {
    Ok(AuthMutation {
        proof: MutationProof::new(
            token.clone(),
            [ORIGIN, "application/json", token.csrf().expose()],
        )?,
        mutation,
        address: IP,
    })
}

pub fn register() -> Result<Mutation, AuthError> {
    Ok(Mutation::Register {
        username: Username::parse("Alice_01")?,
        display_name: DisplayName::parse("Alice <&>")?,
        password: Password::account("correct horse battery")?,
    })
}

pub fn login() -> Result<Mutation, AuthError> {
    Ok(Mutation::Login {
        username: Username::parse("ALICE_01")?,
        password: Password::account("correct horse battery")?,
    })
}
