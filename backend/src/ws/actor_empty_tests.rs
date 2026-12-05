use super::{Fixture, TestResult, accepted, cleanup, drain, enqueue, sink};
use crate::{
    engine::money::ChipAmount,
    ws::{
        RoomHandle, RoomIdentity,
        actor_empty::EmptyDeadline,
        commands::{Message, SystemCommand},
        ownership::OwnerState,
    },
};
use futures_util::FutureExt;
use std::{panic::AssertUnwindSafe, sync::Arc, time::Duration};
use tokio::sync::oneshot;

#[path = "actor_empty_admission_tests.rs"]
mod admission;

#[tokio::test]
async fn empty_timeout_checks_exact_generation_incarnation_and_monotonic_deadline() -> TestResult {
    let (mut f, _service, handle) = Fixture::with_service().await?;
    let result = AssertUnwindSafe(async {
        let delivery = sink(&f.member);
        tokio::time::pause();
        let start = tokio::time::Instant::now();
        enqueue(&handle, &f.member, &delivery)?;
        drain(&mut f)?;
        accepted(&delivery)?;
        assert!(delivery.pop().is_none());
        assert_eq!(f.member.occupancy()?, (0, ChipAmount::ZERO));
        assert!(f.member.seat().is_err());
        assert!(f.actor.snapshot(&f.member.session).is_err());
        let deadline = f.actor.empty.deadline.ok_or("empty deadline")?;
        assert_eq!(deadline.deadline, start + Duration::from_secs(30));
        assert_eq!(f.actor.generation, 0);
        tokio::time::advance(Duration::from_secs(29)).await;
        f.actor.system(SystemCommand::EmptyTimeout(deadline))?;
        assert!(!f.actor.finalize_close()?);
        tokio::time::advance(Duration::from_secs(1)).await;
        let rebound = EmptyDeadline {
            room: RoomIdentity {
                incarnation_id: uuid::Uuid::nil(),
                ..deadline.room
            },
            ..deadline
        };
        f.actor.system(SystemCommand::EmptyTimeout(rebound))?;
        assert!(!f.actor.finalize_close()?);
        f.actor.system(SystemCommand::EmptyTimeout(deadline))?;
        assert!(f.actor.finalize_close()?);
        assert!(matches!(
            f.member.room.owner.lock().map_err(|_| "owner")?.state,
            OwnerState::IntentionalClosed { .. }
        ));
        tokio::time::advance(Duration::from_secs(1)).await;
        let revision = f.actor.revision;
        f.actor.system(SystemCommand::EmptyTimeout(deadline))?;
        assert_eq!(f.actor.revision, revision);
        assert!(delivery.is_open());
        assert!(
            delivery.pop().is_none(),
            "retired member must not receive RoomClosed"
        );
        tokio::time::resume();
        Ok(())
    })
    .catch_unwind()
    .await;
    cleanup(f, result).await
}

#[tokio::test]
async fn successful_admission_rescues_empty_room_and_old_generation_cannot_close_next_gap()
-> TestResult {
    let (mut f, service, handle) = Fixture::with_service().await?;
    let result = AssertUnwindSafe(async {
        let mut request = super::super::super::departure_tests::admission(&f, &service).await?;
        let member = RoomHandle {
            room: Arc::clone(&f.actor.room),
            session: request.session.clone(),
        };
        let delivery = sink(&f.member);
        tokio::time::pause();
        enqueue(&handle, &f.member, &delivery)?;
        drain(&mut f)?;
        accepted(&delivery)?;
        let old = f.actor.empty.deadline.ok_or("deadline")?;
        tokio::time::advance(Duration::from_secs(29)).await;
        request.amount = Some(ChipAmount::ZERO);
        assert!(f.actor.admit_member(&request).is_err());
        assert_eq!(f.actor.empty.deadline, Some(old));
        request.amount = None;
        assert!(f.actor.admit_member(&request)?);
        assert!(member.seat()?.admin);
        f.actor.authorize_admin(&member.session)?;
        assert!(f.actor.empty.deadline.is_none());
        let rescued = f.actor.snapshot(&member.session)?.revision;
        tokio::time::advance(Duration::from_secs(1)).await;
        f.actor.system(SystemCommand::EmptyTimeout(old))?;
        assert_eq!(f.actor.snapshot(&member.session)?.revision, rescued);
        let next_delivery = sink(&member);
        enqueue(&handle, &member, &next_delivery)?;
        drain(&mut f)?;
        accepted(&next_delivery)?;
        let next = f.actor.empty.deadline.ok_or("second deadline")?;
        assert_ne!(next.generation, old.generation);
        tokio::time::advance(Duration::from_secs(30)).await;
        f.actor.system(SystemCommand::EmptyTimeout(EmptyDeadline {
            deadline: next.deadline,
            ..old
        }))?;
        assert!(!f.actor.finalize_close()?);
        f.actor.system(SystemCommand::EmptyTimeout(next))?;
        assert!(f.actor.finalize_close()?);
        tokio::time::resume();
        drop(request);
        Ok(())
    })
    .catch_unwind()
    .await;
    cleanup(f, result).await
}

#[tokio::test]
async fn admission_at_deadline_closes_before_grant_even_when_inbox_wins_selection() -> TestResult {
    let (mut f, service, handle) = Fixture::with_service().await?;
    let result = AssertUnwindSafe(async {
        let mut request = super::super::super::departure_tests::admission(&f, &service).await?;
        let (reply, receiver) = oneshot::channel();
        request.reply = reply;
        let delivery = sink(&f.member);
        tokio::time::pause();
        enqueue(&handle, &f.member, &delivery)?;
        drain(&mut f)?;
        accepted(&delivery)?;
        tokio::time::advance(Duration::from_secs(30)).await;
        f.actor.dispatch(Message::Admit(request))?;
        assert!(matches!(
            receiver.await?,
            Err(crate::ws::admission::AdmissionError::Room)
        ));
        assert!(f.actor.members.is_empty());
        assert!(f.actor.finalize_close()?);
        assert!(delivery.is_open());
        assert!(delivery.pop().is_none());
        tokio::time::resume();
        Ok(())
    })
    .catch_unwind()
    .await;
    cleanup(f, result).await
}
