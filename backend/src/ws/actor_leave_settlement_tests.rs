use super::*;
use crate::{
    engine::{money::Revision, traits::GameEngine},
    ws::{RoomHandle, actor_empty::EmptyDeadline},
};

#[tokio::test]
async fn deferred_leave_keeps_seat_until_exact_commit_and_excludes_retiring_successors()
-> TestResult {
    let (mut f, service, handle) = Fixture::with_service().await?;
    let result = AssertUnwindSafe(async {
        let first = super::super::super::departure_tests::admission(&f, &service).await?;
        let second = super::super::super::departure_tests::admission(&f, &service).await?;
        f.actor.admit_member(&first)?;
        f.actor.admit_member(&second)?;
        let first_member = RoomHandle {
            room: Arc::clone(&f.actor.room),
            session: first.session.clone(),
        };
        let second_member = RoomHandle {
            room: Arc::clone(&f.actor.room),
            session: second.session.clone(),
        };
        tokio::time::pause();
        f.start()?;
        let first_sink = sink(&first_member);
        enqueue(&handle, &first_member, &first_sink)?;
        drain(&mut f)?;
        accepted(&first_sink)?;
        assert!(first_member.seat().is_err());
        assert!(f.actor.admit_member(&first).is_err());
        assert_eq!(f.member.occupancy()?.0, 3);
        let admin_sink = sink(&f.member);

        enqueue(&handle, &f.member, &admin_sink)?;
        drain(&mut f)?;

        accepted(&admin_sink)?;
        assert!(second_member.seat()?.admin);
        assert!(f.member.seat().is_err());
        assert!(f.actor.snapshot(&f.member.session).is_err());
        let last = sink(&second_member);
        enqueue(&handle, &second_member, &last)?;
        drain(&mut f)?;
        accepted(&last)?;
        assert!(last.pop().is_none());
        assert!(
            f.actor
                .members
                .values()
                .all(|member| !member.active && !member.admin)
        );
        assert!(f.actor.empty.deadline.is_none());
        assert!(second_member.seat().is_err());
        let request = f.settlements.try_recv()?;
        let frozen = request.outcome().clone();
        assert_eq!(frozen.start().participants().len(), 3);
        assert!(request.fail());
        let completion = f.actor.settlement.wait().await;
        f.actor.complete_settlement(completion)?;
        assert_eq!(f.actor.members.len(), 3);
        assert_eq!(f.actor.engine.pending_outcome(), Some(&frozen));
        let retained = f
            .actor
            .engine
            .project_for(second.session.principal().player_id())?;
        let circulating = f.actor.circulating;
        tokio::time::advance(Duration::from_secs(60)).await;
        assert!(f.actor.empty.deadline.is_none());
        assert!(!f.actor.finalize_close()?);
        assert_eq!(f.actor.circulating, circulating);
        assert_eq!(
            f.actor
                .engine
                .project_for(second.session.principal().player_id())?,
            retained
        );
        f.actor.retry_settlement()?;
        let request = f.settlements.try_recv()?;
        assert_eq!(request.outcome(), &frozen);
        let revision = f.actor.revision;
        assert!(request.acknowledge(frozen.identity()));
        let completion = f.actor.settlement.wait().await;
        let committed_at = f.actor.clock.now();
        f.actor.complete_settlement(completion)?;
        assert_eq!(f.actor.revision, revision.checked_next()?);
        assert!(f.actor.members.is_empty());
        assert_eq!(
            second_member.occupancy()?,
            (0, crate::engine::money::ChipAmount::ZERO)
        );
        let deadline = f.actor.empty.deadline.ok_or("postcommit grace")?;
        assert_eq!(deadline.deadline, committed_at + Duration::from_secs(30));
        assert!(
            f.actor
                .engine
                .project_for(first.session.principal().player_id())
                .is_err()
        );
        expire_after_full_grace(&mut f, deadline).await?;
        assert!(last.pop().is_none());
        tokio::time::resume();
        drop((first, second));
        Ok(())
    })
    .catch_unwind()
    .await;
    cleanup(f, result).await
}

async fn expire_after_full_grace(f: &mut Fixture, deadline: EmptyDeadline) -> TestResult {
    let committed_revision = f.actor.revision;
    f.drive_settlement().await?;
    assert_eq!(f.actor.revision, committed_revision);
    assert_eq!(f.actor.empty.deadline, Some(deadline));
    assert_eq!(f.actor.circulating, crate::engine::money::ChipAmount::ZERO);
    tokio::time::advance(Duration::from_secs(29)).await;
    f.actor.system(SystemCommand::EmptyTimeout(deadline))?;
    assert!(!f.actor.finalize_close()?);
    tokio::time::advance(Duration::from_secs(1)).await;
    f.actor.system(SystemCommand::EmptyTimeout(deadline))?;
    assert!(f.actor.finalize_close()?);
    Ok(())
}

#[tokio::test]
async fn stale_receipt_keeps_undealt_retirement_and_frozen_hand() -> TestResult {
    let (mut f, service, handle) = Fixture::with_service().await?;
    let result = AssertUnwindSafe(async {
        f.start()?;
        let reservation = super::super::super::departure_tests::admission(&f, &service).await?;
        f.actor.admit_member(&reservation)?;
        let member = RoomHandle {
            room: Arc::clone(&f.actor.room),
            session: reservation.session.clone(),
        };
        let delivery = sink(&member);
        let old_ingress = MemberIngress::new(member.clone())?;
        let turn = f.actor.turn;
        enqueue(&handle, &member, &delivery)?;
        drain(&mut f)?;
        accepted(&delivery)?;
        assert_eq!(f.actor.turn, turn);
        assert_eq!(f.actor.members.len(), 2);
        f.finish()?;
        let final_delivery = sink(&f.member);
        enqueue(&handle, &f.member, &final_delivery)?;
        drain(&mut f)?;
        accepted(&final_delivery)?;
        assert!(final_delivery.pop().is_none());
        let request = f.settlements.try_recv()?;
        let frozen = request.outcome().clone();
        let stale = crate::engine::outcome::OutcomeIdentity::new(
            crate::engine::ids::HandId::from_uuid(uuid::Uuid::nil()),
            frozen.identity().payload_hash(),
        );
        assert!(request.acknowledge(stale));
        let revision = f.actor.revision;
        let completion = f.actor.settlement.wait().await;
        f.actor.complete_settlement(completion)?;
        assert_eq!(f.actor.revision, revision);
        assert_eq!(f.actor.engine.pending_outcome(), Some(&frozen));
        assert_eq!(f.actor.members.len(), 2);
        assert!(f.actor.empty.deadline.is_none());
        assert!(!f.actor.finalize_close()?);
        assert!(member.seat().is_err());
        let chronology = f
            .actor
            .members
            .get(&old_ingress.gate.identity.player)
            .ok_or("retained member")?
            .presence_order;
        let circulating = f.actor.circulating;
        assert!(!f.actor.admit_member(&reservation)?);
        let fresh = MemberIngress::new(member.clone())?;
        assert_ne!(fresh.gate.identity, old_ingress.gate.identity);
        assert!(matches!(
            old_ingress.submit(&delivery, || Ok(())),
            Err(ActorError::Forbidden)
        ));
        assert!(matches!(
            old_ingress.seal(|_| Ok(())),
            Err(ActorError::Forbidden)
        ));
        assert_eq!(
            f.actor
                .members
                .get(&fresh.gate.identity.player)
                .ok_or("reactivated member")?
                .presence_order,
            chronology
        );
        assert_eq!(f.actor.circulating, circulating);
        assert_eq!(f.actor.engine.pending_outcome(), Some(&frozen));
        assert!(member.seat()?.admin);
        let current = sink(&member);
        fresh.submit(&current, || Ok(()))?;
        current.mark_retiring(old_ingress.gate.identity);
        current.finish_retirement(old_ingress.gate.identity);
        current.close_settings_binding(old_ingress.gate.identity);
        assert!(current.is_open());
        fresh.submit(&current, || Ok(()))?;
        drop(reservation);
        Ok(())
    })
    .catch_unwind()
    .await;
    cleanup(f, result).await
}

#[tokio::test]
async fn revision_rejection_reopens_leave_without_engine_mutation() -> TestResult {
    let (mut f, service, handle) = Fixture::with_service().await?;
    let result = AssertUnwindSafe(async {
        let other = super::super::super::departure_tests::admission(&f, &service).await?;
        f.actor.admit_member(&other)?;
        let delivery = sink(&f.member);
        f.actor.revision = Revision::new(u64::MAX);
        enqueue(&handle, &f.member, &delivery)?;
        drain(&mut f)?;
        assert!(matches!(
            serde_json::from_str::<ServerMessage>(&delivery.pop().ok_or("rejection")?)?,
            ServerMessage::CommandResult {
                status: CommandStatus::Rejected { .. },
                ..
            }
        ));
        MemberIngress::new(f.member.clone())?.submit(&delivery, || Ok(()))?;
        assert_eq!(f.actor.members.len(), 2);
        assert!(f.member.seat().is_ok());
        drop(other);
        Ok(())
    })
    .catch_unwind()
    .await;
    cleanup(f, result).await
}
