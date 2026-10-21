use super::Accepted;
use crate::auth::{AuthError, Principal};
use tokio::sync::watch;

pub(super) async fn renew(accepted: &Accepted, mut activity: watch::Receiver<()>) {
    match accepted.session.principal() {
        Principal::Guest { .. } => std::future::pending::<()>().await,
        Principal::Registered { .. } => {}
    }
    while activity.changed().await.is_ok() {
        if !accepted.session.is_valid() {
            return;
        }
        match accepted
            .state
            .auth
            .authenticate(accepted.token.clone())
            .await
        {
            Ok(_) => {}
            Err(AuthError::Limited | AuthError::MaintenanceUnavailable) => {
                if !accepted.session.is_valid() {
                    return;
                }
            }
            Err(
                AuthError::Session
                | AuthError::Unavailable
                | AuthError::Credentials
                | AuthError::Request
                | AuthError::Seated
                | AuthError::Configuration,
            ) => return,
        }
    }
}
