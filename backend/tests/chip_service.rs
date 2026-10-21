//! Real blocking-worker scheduling, bounded admission and cancellation.

use openholdem_backend::{
    chip_service::{ChipServiceError, prepare_custom_solver, with_custom_solver},
    engine::{chips::Denominations, money::ChipAmount},
};

#[tokio::test(flavor = "current_thread")]
async fn blocking_solver_keeps_runtime_responsive_and_retains_permit_on_cancellation()
-> Result<(), Box<dyn std::error::Error>> {
    let denominations = Denominations::new(&[1, 3, 4])?;
    let result = with_custom_solver(denominations.clone(), |table| {
        table.counts(ChipAmount::new(6)?)
    })
    .await?;
    assert_eq!(result, [0, 2, 0]);
    let oversized = with_custom_solver(denominations.clone(), |table| {
        table.counts(ChipAmount::new(1_000_001)?)
    })
    .await;
    assert!(matches!(
        oversized,
        Err(ChipServiceError::Chip(
            openholdem_backend::engine::chips::ChipError::CirculatingLimit
        ))
    ));
    let address = with_custom_solver(denominations.clone(), |table| {
        Ok(std::ptr::from_ref(table).addr())
    })
    .await?;
    let lease = prepare_custom_solver(denominations.clone()).await?;
    let mut leases = vec![lease];
    for coin in 5..=13 {
        leases.push(prepare_custom_solver(Denominations::new(&[1, coin])?).await?);
    }
    let (reused_address, counts, storage) = with_custom_solver(denominations.clone(), |table| {
        Ok((
            std::ptr::from_ref(table).addr(),
            table.counts(ChipAmount::new(6)?)?,
            table.storage_bytes(),
        ))
    })
    .await?;
    assert_eq!(address, reused_address);
    assert_eq!(counts, [0, 2, 0]);
    assert_eq!(storage, 4_000_004);
    assert_eq!(leases.len(), 10);
    drop(leases);
    let (started_tx, started_rx) = tokio::sync::oneshot::channel();
    let (release_tx, release_rx) = std::sync::mpsc::sync_channel(1);
    let (finished_tx, finished_rx) = tokio::sync::oneshot::channel();
    let job = tokio::spawn(with_custom_solver(denominations.clone(), move |table| {
        started_tx
            .send(std::thread::current().id())
            .map_err(|_| openholdem_backend::engine::chips::ChipError::SolverInvariant)?;
        release_rx
            .recv()
            .map_err(|_| openholdem_backend::engine::chips::ChipError::SolverInvariant)?;
        let counts = table.counts(ChipAmount::new(6)?)?;
        finished_tx
            .send(counts)
            .map_err(|_| openholdem_backend::engine::chips::ChipError::SolverInvariant)
    }));
    let worker_thread =
        tokio::time::timeout(std::time::Duration::from_secs(10), started_rx).await??;
    assert_ne!(worker_thread, std::thread::current().id());
    job.abort();
    assert!(job.await.is_err());

    let rejected = with_custom_solver(denominations.clone(), |table| {
        table.counts(ChipAmount::ZERO)
    })
    .await;

    assert!(matches!(rejected, Err(ChipServiceError::Busy)));
    assert!(matches!(
        prepare_custom_solver(denominations).await,
        Err(ChipServiceError::Busy)
    ));
    release_tx.send(())?;
    let counts = tokio::time::timeout(std::time::Duration::from_secs(10), finished_rx).await??;
    assert_eq!(counts, [0, 2, 0]);
    Ok(())
}
