//! Deterministic worker cancellation proof for both public solver APIs.

use openholdem_backend::{
    chip_service::{ChipServiceError, prepare_custom_solver, with_custom_solver},
    engine::chips::Denominations,
};
use std::{
    future::Future,
    task::{Context, Poll, Waker},
    time::Duration,
};

#[test]
fn both_apis_keep_worker_admission_when_queued_requester_is_cancelled()
-> Result<(), Box<dyn std::error::Error>> {
    for prepare in [false, true] {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .max_blocking_threads(1)
            .build()?;
        let (started_tx, started_rx) = std::sync::mpsc::sync_channel(1);
        let (release_tx, release_rx) = std::sync::mpsc::sync_channel(1);
        let blocker = runtime.spawn_blocking(move || {
            started_tx.send(()).expect("requester alive");
            release_rx
                .recv_timeout(Duration::from_secs(10))
                .expect("bounded release");
        });
        started_rx.recv_timeout(Duration::from_secs(10))?;
        let key = Denominations::new(&[1, 3, 4])?;
        {
            let _entered = runtime.enter();
            let mut future = Box::pin(async {
                if prepare {
                    prepare_custom_solver(key.clone()).await.map(drop)
                } else {
                    with_custom_solver(key.clone(), |_| Ok(())).await
                }
            });
            assert!(matches!(
                future
                    .as_mut()
                    .poll(&mut Context::from_waker(Waker::noop())),
                Poll::Pending
            ));
        }

        runtime.block_on(async {
            assert!(matches!(
                prepare_custom_solver(key.clone()).await,
                Err(ChipServiceError::Busy)
            ));
            assert!(matches!(
                with_custom_solver(key.clone(), |_| Ok(())).await,
                Err(ChipServiceError::Busy)
            ));
        });

        release_tx.send(())?;
        runtime.block_on(blocker)?;
        runtime.shutdown_timeout(Duration::from_secs(10));
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        runtime.block_on(prepare_custom_solver(key))?;
        runtime.shutdown_timeout(Duration::from_secs(10));
    }
    Ok(())
}
