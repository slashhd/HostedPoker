use super::{
    AuthError, Session,
    service::{Command, Job},
    sessions::State,
};
use std::time::Duration;
use tokio::{
    sync::{mpsc, oneshot, watch},
    time::{Instant, timeout, timeout_at},
};

pub(super) async fn run(
    mut state: State,
    mut jobs: mpsc::Receiver<Job>,
    mut stopping: watch::Receiver<bool>,
) {
    let mut sweep = tokio::time::interval(Duration::from_secs(1));
    loop {
        tokio::select! {
            biased;
            changed = stopping.changed() => {
                if changed.is_err() || *stopping.borrow() { break; }
            },
            job = jobs.recv() => {
                let Some(job) = job else { break; };
                execute(&mut state, job).await;
                if !state.healthy { break; }
            },
            _ = sweep.tick() => {
                if state.sweep().is_err() { state.fail_closed(); break; }
            },
        }
    }
    jobs.close();
    state.permits.close();
    let deadline = Instant::now() + Duration::from_secs(30);
    while state.healthy {
        let Some(job) = jobs.recv().await else {
            break;
        };
        if timeout_at(deadline, execute(&mut state, job))
            .await
            .is_err()
        {
            state.fail_closed();
        }
    }
    state.fail_closed();
}

async fn execute(state: &mut State, job: Job) {
    let Job { command, _permit } = job;
    let result = timeout(Duration::from_secs(15), async {
        match command {
            #[cfg(test)]
            Command::AfterCommit(barrier) => state.after_commit = Some(barrier),
            Command::Session(token, address, reply) => {
                let result = async {
                    state.limits.address(address, state.clock.now()?.0)?;
                    if let Some(token) = token {
                        match state.resolve(&token).await {
                            Ok(principal) => return Ok(Session { token, principal }),
                            Err(AuthError::Session) => {}
                            Err(error) => return Err(error),
                        }
                    }
                    state.ephemeral(None)
                }
                .await;
                respond(state, reply, result);
            }
            Command::Mutate(request, reply) => {
                let result = state.mutate(request).await;
                respond(state, reply, result);
            }
            Command::Authenticate(token, reply) => {
                let result = state.authenticate(&token).await;
                respond(state, reply, result);
            }
            Command::Reserve(token, room, reply) => {
                let result = state.reserve(&token, room).await;
                respond(state, reply, result);
            }
        }
    })
    .await;
    if result.is_err() {
        state.fail_closed();
    }
}

fn respond<Value>(
    state: &mut State,
    reply: oneshot::Sender<Result<Value, AuthError>>,
    result: Result<Value, AuthError>,
) {
    if matches!(result, Err(AuthError::Unavailable)) {
        state.fail_closed();
    }
    drop(reply.send(result));
}
