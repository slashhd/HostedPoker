//! Local TCP and reverse-proxy listeners.

use super::AppError;
use axum::Router;
use openholdem_backend::{
    auth::{RequestPolicy, TransportSecurity},
    config::Configuration,
};
use std::{env, ffi::OsStr, io, net::SocketAddr, sync::Arc};
use tokio::{net::TcpListener, sync::Notify};

#[cfg(unix)]
mod proxy;

pub(super) enum Listener {
    Local(TcpListener),
    #[cfg(unix)]
    Proxy(proxy::ProxyListener),
}

impl Listener {
    pub(super) async fn configure() -> Result<(Self, RequestPolicy), AppError> {
        let mut arguments = env::args_os().skip(1);
        let mode = arguments.next();
        if arguments.next().is_some() {
            return Err(AppError::Usage);
        }
        match mode.as_deref() {
            Some(mode) if mode == OsStr::new("--local") => {
                let mut configuration = Configuration::default();
                match env::var("OPENHOLDEM_PORT") {
                    Ok(value) => {
                        configuration
                            .listen_address
                            .set_port(value.parse::<u16>().map_err(|_| AppError::Port)?);
                    }
                    Err(env::VarError::NotPresent) => {}
                    Err(env::VarError::NotUnicode(_)) => return Err(AppError::Port),
                }
                configuration.validate().map_err(|_| AppError::Port)?;
                let address = configuration.listen_address;
                let policy = RequestPolicy::new(
                    &format!("http://{address}"),
                    TransportSecurity::ExplicitLanHttp,
                )?;
                Ok((Self::Local(TcpListener::bind(address).await?), policy))
            }
            #[cfg(unix)]
            Some(mode) if mode == OsStr::new("--server") => {
                let (listener, policy) = proxy::ProxyListener::configure()?;
                Ok((Self::Proxy(listener), policy))
            }
            _ => Err(AppError::Usage),
        }
    }

    pub(super) async fn serve(self, app: Router, stop: Arc<Notify>) -> io::Result<()> {
        let shutdown = async move { stop.notified().await };
        match self {
            Self::Local(listener) => {
                println!(
                    "OpenHoldem listening at http://{} (loopback only)",
                    listener.local_addr()?
                );
                axum::serve(
                    listener,
                    app.into_make_service_with_connect_info::<SocketAddr>(),
                )
                .with_graceful_shutdown(shutdown)
                .await
            }
            #[cfg(unix)]
            Self::Proxy(listener) => listener.serve(app, shutdown).await,
        }
    }
}

pub(super) fn shutdown_signal() -> io::Result<impl Future<Output = io::Result<()>>> {
    #[cfg(unix)]
    let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    Ok(async move {
        #[cfg(unix)]
        return tokio::select! {
            result = tokio::signal::ctrl_c() => result,
            _ = terminate.recv() => Ok(()),
        };
        #[cfg(not(unix))]
        tokio::signal::ctrl_c().await
    })
}
