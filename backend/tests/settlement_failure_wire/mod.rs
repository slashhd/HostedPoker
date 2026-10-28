use crate::{http::Http, socket, support::Table};
use futures_util::FutureExt;
use std::{panic::AssertUnwindSafe, time::Duration};

mod checks;
mod observations;
mod opening;
mod scenario;
mod transitions;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
type ScenarioResult = std::result::Result<(), String>;
const BOUND: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseTiming {
    BeforeFailure,
    AfterFailure,
    AfterCommit,
}

#[derive(Default)]
struct Owned {
    table: Option<Table>,
    subscribers: Vec<socket::Socket>,
    requester: Option<socket::Socket>,
    lobby: Option<socket::Socket>,
}

pub async fn exercise(timing: CloseTiming) -> Result {
    let (mut http, _) = {
        let fixture = crate::rooms::Fixture::new().await?;
        Http::start(fixture).await?
    };
    let mut owned = Owned::default();
    let mut panic = None;
    let result: ScenarioResult = match tokio::time::timeout(
        Duration::from_secs(60),
        AssertUnwindSafe(scenario::run(&mut http, &mut owned, timing)).catch_unwind(),
    )
    .await
    {
        Ok(Ok(result)) => result.map_err(|error| error.to_string()),
        Ok(Err(payload)) => {
            panic = Some(payload);
            Err("wire scenario panicked".to_owned())
        }
        Err(error) => Err(error.to_string()),
    };
    let cleanup = owned.finish(result.is_ok()).await;
    let shutdown = http.close().await.map_err(|error| error.to_string());
    drop(http);
    if let Some(payload) = panic {
        std::panic::resume_unwind(payload);
    }
    match (result, cleanup, shutdown) {
        (Ok(()), Ok(()), Ok(())) => {
            println!(
                "native control + authenticated WS observations: {timing:?}; explicit failure, identical native retry, exact fixture receipt only; observed completion and terminal ordering; owned resources cleaned; no DB durability claim"
            );
            Ok(())
        }
        (scenario, cleanup, shutdown) => Err(format!(
            "wire settlement scenario={scenario:?}; cleanup={cleanup:?}; shutdown={shutdown:?}"
        )
        .into()),
    }
}

impl Owned {
    async fn finish(mut self, success: bool) -> ScenarioResult {
        let mut errors = Vec::new();
        self.subscribers.extend(self.requester.take());
        self.subscribers.extend(self.lobby.take());
        for socket in &mut self.subscribers {
            match tokio::time::timeout(BOUND, socket.close(None)).await {
                Ok(Ok(())) => {}
                other => errors.push(format!("socket close: {other:?}")),
            }
        }
        drop(self.subscribers);
        if let Some(mut table) = self.table {
            if !success {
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
                Err(error) if error.is_cancelled() && !success => {}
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
