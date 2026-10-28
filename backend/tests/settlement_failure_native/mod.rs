mod controls;
mod flow;
mod outcome;
mod scenarios;

use crate::{
    rooms::{Fixture, TestResult},
    support::Poker,
};
use futures_util::FutureExt;
use std::{panic::AssertUnwindSafe, time::Duration};

#[derive(Clone, Copy)]
pub enum Case {
    RepeatedFailure,
    PauseBeforeFailure,
    PauseDuringFailure,
    PriorResult,
    Authorization,
}

pub async fn run(case: Case) -> TestResult {
    let mut fixture = Fixture::new().await?;
    let created = Poker::new(&mut fixture)
        .await
        .map_err(|error| error.to_string());
    let mut poker = match created {
        Ok(poker) => poker,
        Err(error) => {
            let cleanup = fixture.close().await;
            drop(fixture);
            cleanup?;
            return Err(error.into());
        }
    };
    let result = tokio::time::timeout(
        Duration::from_secs(15),
        AssertUnwindSafe(scenarios::exercise(case, &mut poker, &mut fixture)).catch_unwind(),
    )
    .await
    .map(|result| result.map(|result| result.map_err(|error| error.to_string())));
    let actor_cleanup = AssertUnwindSafe(poker.close())
        .catch_unwind()
        .await
        .map(|result| result.map_err(|error| error.to_string()));
    let cleanup = fixture.close().await;
    drop(fixture);
    cleanup?;
    match actor_cleanup {
        Ok(result) => result?,
        Err(payload) => std::panic::resume_unwind(payload),
    }
    match result? {
        Ok(result) => result.map_err(Into::into),
        Err(payload) => std::panic::resume_unwind(payload),
    }
}
