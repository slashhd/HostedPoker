use super::{AuthError, Workers};
use std::{future::Future, sync::mpsc, task::Poll, time::Duration};
use tokio::sync::oneshot;

static WORKERS: Workers = Workers::new();

#[tokio::test]
async fn cancelled_hash_requesters_retain_active_and_job_permits()
-> Result<(), Box<dyn std::error::Error>> {
    let mut requesters = Vec::new();
    let mut releases = Vec::new();
    let mut completions = Vec::new();
    for _ in 0..4 {
        let (started, reached) = oneshot::channel();
        let (release, resume) = mpsc::channel();
        let (finished, completion) = oneshot::channel();
        requesters.push(tokio::spawn(WORKERS.run(move || {
            started.send(()).map_err(|()| AuthError::Unavailable)?;
            resume.recv().map_err(|_| AuthError::Unavailable)?;
            finished.send(()).map_err(|()| AuthError::Unavailable)
        })));
        releases.push(release);
        completions.push(completion);
        tokio::time::timeout(Duration::from_secs(10), reached).await??;
    }
    let mut queued = Vec::new();
    for _ in 0..124 {
        let mut pending = Box::pin(WORKERS.run(|| Ok(())));
        std::future::poll_fn(|context| {
            assert!(pending.as_mut().poll(context).is_pending());
            Poll::Ready(())
        })
        .await;
        queued.push(pending);
    }

    for requester in requesters {
        requester.abort();
        assert!(requester.await.is_err_and(|error| error.is_cancelled()));
    }

    let mut overflow = Box::pin(WORKERS.run(|| Ok(())));
    std::future::poll_fn(|context| {
        assert!(matches!(
            overflow.as_mut().poll(context),
            Poll::Ready(Err(AuthError::Limited))
        ));
        Poll::Ready(())
    })
    .await;
    drop(overflow);
    for pending in &mut queued {
        std::future::poll_fn(|context| {
            assert!(pending.as_mut().poll(context).is_pending());
            Poll::Ready(())
        })
        .await;
    }
    drop(queued);
    for release in releases {
        release.send(())?;
    }
    for completion in completions {
        tokio::time::timeout(Duration::from_secs(10), completion).await??;
    }
    tokio::time::timeout(Duration::from_secs(10), WORKERS.run(|| Ok(()))).await??;
    Ok(())
}
