#[path = "../support/database.rs"]
mod database;

use openholdem_backend::{
    auth::{
        AuthMutation, AuthRuntime, AuthService, Mutation, MutationProof, RequestPolicy,
        SessionToken, SystemClock, TransportSecurity,
    },
    db::Database,
    ws::{
        RoomIdentity,
        admission::{AdmissionContext, CreateRoom, JoinRoom, JoinTarget},
        registry::RoomRegistry,
        runtime::{RoomRuntime, RoomService},
        settings::{RoomSettings, RoomSettingsInput},
    },
};
use std::{
    net::{IpAddr, Ipv4Addr},
    sync::Arc,
};

pub type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

pub struct Fixture {
    pub rooms: RoomService,
    pub owner: RoomRuntime,
    pub registry: RoomRegistry,
    pub auth: AuthService,
    auth_owner: AuthRuntime,
    database: Database,
    _disk: database::TemporaryDatabase,
    address: u32,
}

impl Fixture {
    pub async fn new() -> Result<Self> {
        let disk = database::TemporaryDatabase::new()?;
        let database = Database::open(&disk.path()).await?;
        let (auth, auth_owner) = AuthRuntime::start(
            &database,
            RequestPolicy::new("https://poker.example", TransportSecurity::Https)?,
            Arc::new(SystemClock),
        )
        .await?;
        let registry = RoomRegistry::new(database.clone(), auth.clone());
        let (rooms, owner) = RoomRuntime::start(registry.clone());
        Ok(Self {
            rooms,
            owner,
            registry,
            auth,
            auth_owner,
            database,
            _disk: disk,
            address: 1,
        })
    }

    pub fn context(&self, token: &SessionToken) -> AdmissionContext {
        AdmissionContext {
            token: token.clone(),
            address: IpAddr::V4(Ipv4Addr::from(self.address)),
        }
    }

    pub async fn guest(&mut self) -> Result<SessionToken> {
        self.address = self.address.checked_add(1).ok_or("address overflow")?;
        let address = IpAddr::V4(Ipv4Addr::from(self.address));
        let bootstrap = self.auth.session(None, address).await?;
        Ok(self
            .auth
            .mutate(AuthMutation {
                proof: MutationProof::new(
                    bootstrap.token.clone(),
                    [
                        "https://poker.example",
                        "application/json",
                        bootstrap.token.csrf().expose(),
                    ],
                )?,
                mutation: Mutation::Guest,
                address,
            })
            .await?
            .token)
    }

    pub async fn close(&mut self) -> Result {
        assert!(self.owner.shutdown().await?.is_empty());
        self.auth_owner.shutdown().await?;
        self.database.pool().close().await;
        Ok(())
    }
}

pub fn creation(name: &str) -> Result<CreateRoom> {
    Ok(CreateRoom {
        hidden: false,
        settings: RoomSettings::parse(RoomSettingsInput::defaults(name)?)?,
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
