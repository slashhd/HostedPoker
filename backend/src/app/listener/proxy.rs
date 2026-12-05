//! HTTPS deployment behind a local proxy with access to a private socket.

use crate::app::AppError;
use axum::{
    Router,
    extract::{ConnectInfo, Request},
    http::StatusCode,
    middleware::{self, Next},
    response::Response,
};
use openholdem_backend::auth::{RequestPolicy, TransportSecurity};
use std::{
    env, fs, io,
    net::{IpAddr, SocketAddr},
    os::unix::fs::PermissionsExt,
    path::PathBuf,
};
use tokio::net::UnixListener;

const CLIENT_IP: &str = "x-openholdem-client-ip";

pub(in crate::app) struct ProxyListener {
    listener: UnixListener,
    socket: SocketFile,
    origin: String,
}

struct SocketFile(PathBuf);

impl Drop for SocketFile {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_file(&self.0)
            && error.kind() != io::ErrorKind::NotFound
        {
            eprintln!(
                "Cannot remove OpenHoldem socket {}: {error}",
                self.0.display()
            );
        }
    }
}

impl ProxyListener {
    pub(super) fn configure() -> Result<(Self, RequestPolicy), AppError> {
        let origin = env::var("OPENHOLDEM_PUBLIC_ORIGIN").map_err(|_| AppError::Origin)?;
        let policy = RequestPolicy::new(&origin, TransportSecurity::Https)?;
        let path = env::var_os("OPENHOLDEM_SOCKET")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .ok_or(AppError::SocketPath)?;
        let parent = path.parent().ok_or(AppError::SocketPath)?;
        let directory = fs::metadata(parent)?;
        if !directory.is_dir() || directory.permissions().mode() & 0o007 != 0 {
            return Err(AppError::SocketPath);
        }
        let listener = UnixListener::bind(&path)?;
        let socket = SocketFile(path);
        fs::set_permissions(&socket.0, fs::Permissions::from_mode(0o660))?;
        Ok((
            Self {
                listener,
                socket,
                origin,
            },
            policy,
        ))
    }

    pub(super) async fn serve(
        self,
        app: Router,
        shutdown: impl Future<Output = ()> + Send + 'static,
    ) -> io::Result<()> {
        let Self {
            listener,
            socket,
            origin,
        } = self;
        println!("OpenHoldem serving {origin} through {}", socket.0.display());
        axum::serve(listener, app.layer(middleware::from_fn(proxy_client)))
            .with_graceful_shutdown(shutdown)
            .await
    }
}

async fn proxy_client(mut request: Request, next: Next) -> Result<Response, StatusCode> {
    let mut addresses = request.headers().get_all(CLIENT_IP).iter();
    let address = addresses
        .next()
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<IpAddr>().ok())
        .filter(|_| addresses.next().is_none())
        .ok_or(StatusCode::BAD_REQUEST)?;
    request.headers_mut().remove(CLIENT_IP);
    request
        .extensions_mut()
        .insert(ConnectInfo(SocketAddr::new(address.to_canonical(), 0)));
    Ok(next.run(request).await)
}
