use super::*;
use crate::ws::wire_settings::SettingsPreparationError;

#[tokio::test]
async fn queued_settings_results_precede_leave_ack_on_two_sockets_and_old_cleanup_cannot_rebind()
-> TestResult {
    settings_before_leave(false).await
}

#[tokio::test]
async fn final_pending_leave_drains_settings_before_ack_without_old_binding_output() -> TestResult {
    settings_before_leave(true).await
}

async fn settings_before_leave(final_pending: bool) -> TestResult {
    let (mut f, service, handle) = Fixture::with_service().await?;
    let result = AssertUnwindSafe(async {
        let delivery = sink(&f.member);
        let second = sink(&f.member);
        let ingress = MemberIngress::new(f.member.clone())?;
        let (registration, sender) = request(&f.member, &delivery)?;
        ingress.submit(&delivery, || handle.begin_wire_settings(registration))?;
        drain(&mut f)?;
        let other = super::super::super::departure_tests::admission(&f, &service).await?;
        if final_pending {
            f.start()?;
            f.finish()?;
        } else {
            f.actor.admit_member(&other)?;
        }
        let (registration, queued) = request(&f.member, &second)?;
        ingress.submit(&second, || handle.begin_wire_settings(registration))?;
        let old_reply = request(&f.member, &delivery)?.0.reply;

        enqueue(&handle, &f.member, &delivery)?;
        drain(&mut f)?;

        for socket in [&delivery, &second] {
            assert!(matches!(serde_json::from_str::<ServerMessage>(&socket.pop().ok_or("settings rejection")?)?,
                ServerMessage::CommandResult { command_id, status: CommandStatus::Rejected { .. }, .. }
                    if command_id == command(20)));
        }
        accepted(&delivery)?;
        assert!(delivery.is_open() && second.is_open());
        assert!(delivery.pop().is_none() && second.pop().is_none());
        if final_pending {
            assert_eq!(f.actor.members.len(), 1);
            assert!(f.actor.empty.deadline.is_none());
            assert!(f.actor.admit_member(&other)?);
            assert!(f.actor.members.get(&other.session.principal().player_id()).is_some_and(|m| m.admin));
        }
        assert!(sender.send(Err(SettingsPreparationError::Busy)).is_ok());
        let revision = f.actor.revision;
        let completion = f.actor.wire_settings.wait().await;
        f.actor.complete_wire_settings(completion)?;
        drop(old_reply);
        assert_eq!(f.actor.revision, revision);
        assert!(delivery.is_open());
        assert!(delivery.pop().is_none() && second.pop().is_none());
        assert!(!delivery.bind_member(ingress));
        drop((other, queued));
        Ok(())
    }).catch_unwind().await;
    cleanup(f, result).await
}
