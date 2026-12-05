//! Local startup composition and ordered resource shutdown.

mod frontend;

use openholdem_backend::{
    api::{self, ApiState},
    auth::{AuthError, AuthRuntime, Clock, RequestPolicy, SystemClock, TransportSecurity},
    config::{Configuration, ConfigurationError},
    db::{Database, DatabaseError, persistence::PersistenceCoordinator},
    ws::{
        handler::{self, WsState},
        registry::RoomRegistry,
        runtime::{RoomRuntime, RuntimeError},
    },
};
use std::{env, future::IntoFuture, net::SocketAddr, path::PathBuf, sync::Arc};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("usage: openholdem-backend --local (only loopback HTTP is supported)")]
    Usage,
    #[error("OPENHOLDEM_PORT must be a nonzero port from 1 to 65535")]
    Port,
    #[error(transparent)]
    Configuration(#[from] ConfigurationError),
    #[error("frontend files unavailable at {path}: {source}")]
    Frontend {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("frontend loader failed: {0}")]
    Loader(#[from] tokio::task::JoinError),
    #[cfg(feature = "portable-release")]
    #[error("failed to locate the portable OpenHoldem installation: {0}")]
    Installation(std::io::Error),
    #[error("database startup failed: {0}")]
    Database(#[from] DatabaseError),
    #[error("authentication lifecycle failed: {0}")]
    Auth(#[from] AuthError),
    #[error("room lifecycle failed: {0}")]
    Room(#[from] RuntimeError),
    #[error("durable runtime unexpectedly returned {0} manual settlements")]
    PendingSettlements(usize),
    #[error("{0} exceeded the shared 30-second shutdown window; durability is unconfirmed")]
    ShutdownTimeout(&'static str),
    #[error("shutdown failed: {0:?}")]
    Shutdown(Vec<Self>),
    #[error("local HTTP server or Ctrl-C handler failed: {0}")]
    Io(#[from] std::io::Error),
}

fn configuration() -> Result<Configuration, AppError> {
    {
        let mut arguments = env::args_os().skip(1);
        if arguments.next().as_deref() != Some(std::ffi::OsStr::new("--local"))
            || arguments.next().is_some()
        {
            return Err(AppError::Usage);
        }
    }
    let mut configuration = Configuration::default();
    match env::var("OPENHOLDEM_PORT") {
        Ok(value) => {
            let port = value.parse::<u16>().map_err(|_| AppError::Port)?;
            if port == 0 {
                return Err(AppError::Port);
            }
            configuration.listen_address.set_port(port);
        }
        Err(env::VarError::NotPresent) => {}
        Err(env::VarError::NotUnicode(_)) => return Err(AppError::Port),
    }
    configuration.validate()?;
    Ok(configuration)
}

pub async fn run() -> Result<(), AppError> {
    let configuration = configuration()?;
    let origin = format!("http://{}", configuration.listen_address);
    let policy = RequestPolicy::new(&origin, TransportSecurity::ExplicitLanHttp)?;
    #[cfg(feature = "portable-release")]
    let (frontend_path, data_directory) = {
        let executable = env::current_exe().map_err(AppError::Installation)?;
        let directory = executable.parent().ok_or_else(|| {
            AppError::Installation(std::io::Error::other("executable has no parent directory"))
        })?;
        (directory.join("web"), directory.to_path_buf())
    };
    #[cfg(not(feature = "portable-release"))]
    let (frontend_path, data_directory) = {
        let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        (directory.join("../frontend/dist"), directory)
    };
    let database_path = env::var_os("OPENHOLDEM_DB_PATH")
        .map_or_else(|| data_directory.join("openholdem.sqlite"), PathBuf::from);
    let frontend = tokio::task::spawn_blocking(move || frontend::load(&frontend_path)).await??;
    let listener = tokio::net::TcpListener::bind(configuration.listen_address).await?;
    let database = Database::open(&database_path).await?;
    let mut deadline = None;
    let result = async {
        let clock: Arc<dyn Clock> = Arc::new(SystemClock);
        let (auth, mut auth_owner) =
            AuthRuntime::start(&database, policy.clone(), Arc::clone(&clock)).await?;
        let writer = PersistenceCoordinator::start(database.clone());
        let registry = RoomRegistry::new(database.clone(), auth);
        let (rooms, mut room_owner) =
            RoomRuntime::start_durable(registry.clone(), writer.client(), clock);
        let state = ApiState::new(registry.clone(), policy.clone());
        drop(registry);
        let api = api::router(state.clone())
            .merge(api::room_mutations::router(state.clone(), rooms.clone()))
            .merge(handler::router(WsState::with_rooms(rooms, policy.clone())));
        drop(state);
        let app = api.merge(frontend);
        if let Some(warning) = policy.warning() {
            eprintln!("WARNING: {warning}");
        }
        println!("OpenHoldem listening at {origin} (loopback only)");
        let shutdown = Arc::new(tokio::sync::Notify::new());
        let stopping = Arc::clone(&shutdown);
        let server = axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .with_graceful_shutdown(async move { stopping.notified().await })
        .into_future();
        tokio::pin!(server);
        let completed = tokio::select! {
            result = &mut server => Some(result),
            signal = tokio::signal::ctrl_c() => {
                if let Err(error) = signal {
                    eprintln!("Ctrl-C handler failed; shutting down: {error}");
                }
                shutdown.notify_one();
                None
            }
        };
        // Stop actors and revoke every socket lease before waiting for HTTP draining.
        let limit = tokio::time::Instant::now() + std::time::Duration::from_secs(30);
        deadline = Some(limit);
        let room_result = tokio::time::timeout_at(limit, room_owner.shutdown()).await;
        let auth_result = tokio::time::timeout_at(limit, auth_owner.shutdown()).await;
        let server_result = tokio::time::timeout_at(limit, async {
            match completed {
                Some(result) => result,
                None => server.await,
            }
        })
        .await;
        let writer_result = tokio::time::timeout_at(limit, writer.shutdown()).await;
        let room_result = match room_result {
            Ok(Ok(pending)) if pending.is_empty() => Ok(()),
            Ok(Ok(pending)) => Err(AppError::PendingSettlements(pending.len())),
            Ok(Err(error)) => Err(AppError::Room(error)),
            Err(_) => Err(AppError::ShutdownTimeout("rooms")),
        };
        let failures: Vec<_> = [
            room_result,
            auth_result
                .map_err(|_| AppError::ShutdownTimeout("authentication"))
                .and_then(|result| result.map_err(AppError::Auth)),
            server_result
                .map_err(|_| AppError::ShutdownTimeout("HTTP server"))
                .and_then(|result| result.map_err(AppError::Io)),
            writer_result
                .map_err(|_| AppError::ShutdownTimeout("SQLite writer"))
                .and_then(|result| result.map_err(AppError::Loader)),
        ]
        .into_iter()
        .filter_map(Result::err)
        .collect();
        if failures.is_empty() {
            Ok(())
        } else {
            Err(AppError::Shutdown(failures))
        }
    }
    .await;
    let limit = deadline
        .unwrap_or_else(|| tokio::time::Instant::now() + std::time::Duration::from_secs(30));
    if tokio::time::timeout_at(limit, database.pool().close())
        .await
        .is_ok()
    {
        result
    } else {
        let mut failures: Vec<_> = result.err().into_iter().collect();
        failures.push(AppError::ShutdownTimeout("database"));
        Err(AppError::Shutdown(failures))
    }
}
