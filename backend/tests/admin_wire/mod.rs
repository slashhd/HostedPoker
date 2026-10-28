use crate::{http::Http, rooms, socket, support::Table};
use futures_util::FutureExt;
use std::{panic::AssertUnwindSafe, time::Duration};

mod lifecycle;
mod observe;
mod retry;
mod scenario;
mod security;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
const BOUND: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug)]
pub enum Scenario {
    Between,
    Subscribed,
    Live,
    RetryPause,
    RetryCloseBefore,
    RetryCloseAfter,
    Authority,
    Expiry,
    Revoked,
}

#[derive(Default)]
struct Owned {
    table: Option<Table>,
    sockets: Vec<socket::Socket>,
    extra: Vec<socket::Socket>,
}

pub async fn exercise(scenario: Scenario) -> Result {
    let clock = std::sync::Arc::new(security::Clock::new());
    let (mut http, _) = {
        let fixture = match scenario {
            Scenario::Expiry => rooms::Fixture::with_clock(clock.clone()).await?,
            Scenario::Between
            | Scenario::Subscribed
            | Scenario::Live
            | Scenario::RetryPause
            | Scenario::RetryCloseBefore
            | Scenario::RetryCloseAfter
            | Scenario::Authority
            | Scenario::Revoked => rooms::Fixture::new().await?,
        };
        Http::start(fixture).await?
    };
    let mut owned = Owned::default();
    let mut panic = None;
    let result = match tokio::time::timeout(
        Duration::from_secs(60),
        AssertUnwindSafe(scenario::run(&mut http, &mut owned, (scenario, &clock))).catch_unwind(),
    )
    .await
    {
        Ok(Ok(result)) => result.map_err(|error| error.to_string()),
        Ok(Err(payload)) => {
            panic = Some(payload);
            Err("admin wire scenario panicked".to_owned())
        }
        Err(error) => Err(error.to_string()),
    };
    let cleanup = owned.finish().await;
    let shutdown = tokio::time::timeout(BOUND, http.close()).await;
    let shutdown = match shutdown {
        Ok(result) => result.map_err(|error| error.to_string()),
        Err(error) => Err(error.to_string()),
    };
    drop(http);
    if let Some(payload) = panic {
        std::panic::resume_unwind(payload);
    }
    match (result, cleanup, shutdown) {
        (Ok(()), Ok(()), Ok(())) => {
            println!(
                "authenticated wire Pause/Resume {scenario:?}: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim"
            );
            Ok(())
        }
        other => Err(format!("admin wire scenario/cleanup/shutdown: {other:?}").into()),
    }
}

impl Owned {
    async fn finish(mut self) -> std::result::Result<(), String> {
        let mut errors = Vec::new();
        self.sockets.append(&mut self.extra);
        for socket in &mut self.sockets {
            match tokio::time::timeout(BOUND, socket.close(None)).await {
                Ok(
                    Ok(())
                    | Err(
                        tokio_tungstenite::tungstenite::Error::AlreadyClosed
                        | tokio_tungstenite::tungstenite::Error::ConnectionClosed,
                    ),
                ) => {}
                other => errors.push(format!("socket close: {other:?}")),
            }
        }
        drop(self.sockets);
        if let Some(mut table) = self.table {
            let owned_abort = !table.task.is_finished();
            if owned_abort {
                table.task.abort();
            }
            let joined = match tokio::time::timeout(BOUND, &mut table.task).await {
                Ok(joined) => joined,
                Err(error) => {
                    errors.push(format!("actor join deadline: {error}"));
                    table.task.abort();
                    table.task.await
                }
            };
            match joined {
                Ok(Ok(())) => {}
                Err(error) if error.is_cancelled() && owned_abort => {}
                other => errors.push(format!("actor join: {other:?}")),
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("; "))
        }
    }
}
