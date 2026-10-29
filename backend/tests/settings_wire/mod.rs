mod fixture;
mod modes;
mod rejections;

use futures_util::FutureExt;
use std::panic::AssertUnwindSafe;

#[derive(Clone, Copy, Debug)]
pub enum Scenario {
    Numeric,
    Automatic,
    Custom,
    InvalidBounds,
    NumericVisuals,
    InvalidTemplate,
    OtherSeat,
    NonAdmin,
    Foreign,
    Malformed,
}

pub async fn exercise(scenario: Scenario) -> crate::rooms::TestResult {
    let mut fixture = fixture::Fixture::new().await?;
    let result = AssertUnwindSafe(async {
        match scenario {
            Scenario::Numeric | Scenario::Automatic | Scenario::Custom => {
                modes::run(&mut fixture, scenario).await
            }
            Scenario::InvalidBounds
            | Scenario::NumericVisuals
            | Scenario::InvalidTemplate
            | Scenario::OtherSeat
            | Scenario::NonAdmin
            | Scenario::Foreign
            | Scenario::Malformed => rejections::run(&mut fixture, scenario).await,
        }
    })
    .catch_unwind()
    .await;
    let result = result.map(|result| result.map_err(|error| error.to_string()));
    let cleanup = fixture.close().await;
    drop(fixture);
    match result {
        Ok(result) => {
            result?;
            cleanup?;
            println!(
                "wire settings {scenario:?}: verified; sockets/server/rooms/auth/database cleanup complete; fixture receipts only, no DB durability claim"
            );
            Ok(())
        }
        Err(payload) => {
            drop(cleanup);
            std::panic::resume_unwind(payload)
        }
    }
}
