use super::Budgets;
use crate::{engine::ids::PlayerId, protocol::errors::ProtocolError};
use std::time::Duration;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[tokio::test]
async fn global_capacity_is_released_when_reservations_drop() -> TestResult {
    let budgets = Budgets::default();
    let mut reservations = Vec::new();
    for player in 0..512 {
        reservations.push(budgets.reserve(PlayerId::from_uuid(Uuid::from_u128(player)))?);
    }
    let other = PlayerId::from_uuid(Uuid::from_u128(512));
    assert!(matches!(
        budgets.reserve(other),
        Err(ProtocolError::RateLimited {})
    ));
    drop(reservations.pop());
    let restored = budgets.reserve(other)?;
    drop(reservations);
    drop(restored);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn principal_rate_is_shared_and_refills_at_one_hundred_per_minute() -> TestResult {
    let budgets = Budgets::default();
    let player = PlayerId::from_uuid(Uuid::nil());
    let first = budgets.reserve(player)?;
    let second = budgets.reserve(player)?;
    assert!(matches!(
        budgets.reserve(player),
        Err(ProtocolError::RateLimited {})
    ));
    for _ in 0..5 {
        first.consume()?;
        second.consume()?;
    }
    assert!(matches!(
        first.consume(),
        Err(ProtocolError::RateLimited {})
    ));
    drop(first);
    for _ in 0..100 {
        tokio::time::advance(Duration::from_millis(600)).await;
        second.consume()?;
    }
    assert!(matches!(
        second.consume(),
        Err(ProtocolError::RateLimited {})
    ));
    drop(second);
    Ok(())
}
