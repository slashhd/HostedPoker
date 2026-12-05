use super::{Fixture, TestResult, cleanup, command, depart, request, sink};
use crate::{
    engine::money::Revision,
    protocol::{
        dto::counts::V1,
        events::{ChangeKind, CommandStatus, ServerMessage},
    },
    ws::{
        PreparedSettings,
        ingress::MemberIngress,
        ownership::AdmissionRequest,
        settings::{RoomSettings, RoomSettingsInput},
        wire_settings::SettingsPreparationError,
    },
};
use futures_util::FutureExt;
use std::panic::AssertUnwindSafe;
use tokio::sync::oneshot;

fn update(revision: u64) -> Result<ServerMessage, Box<dyn std::error::Error>> {
    let mut snapshot = crate::protocol::export::fixtures()?
        .server
        .into_iter()
        .find_map(|message| {
            if let ServerMessage::RoomSnapshot { snapshot, .. } = message {
                Some(snapshot)
            } else {
                None
            }
        })
        .ok_or("snapshot fixture")?;
    snapshot.revision = Revision::new(revision).into();
    Ok(ServerMessage::RoomUpdated {
        protocol_version: V1,
        change_kind: ChangeKind::StateChanged,
        snapshot,
    })
}

#[tokio::test]
async fn same_room_readmission_preserves_fifo_and_ignores_all_old_generation_cleanup() -> TestResult
{
    for failure in [false, true] {
        let (mut fixture, service, handle) = Fixture::with_service().await?;
        let result = AssertUnwindSafe(async {
            let delivery = sink(&fixture.member);
            let (registration, sender) = request(&fixture.member, &delivery)?;
            let stale = request(&fixture.member, &delivery)?.0.reply;
            fixture.actor.begin_wire_settings(registration);
            let other = super::super::super::departure_tests::admission(&fixture, &service).await?;
            fixture.actor.admit_member(&other)?;
            let old = MemberIngress::new(fixture.member.clone())?;
            let lease = fixture
                .actor
                .members
                .get(&old.gate.identity.player)
                .ok_or("member")?
                .lease
                .clone();
            let first = update(1)?;
            delivery.push(&first);

            let rejected_revision = fixture.actor.revision;
            depart(&mut fixture, &handle).await?;
            let (reply, _) = oneshot::channel();
            assert!(fixture.actor.admit_member(&AdmissionRequest {
                access: crate::ws::access::AdmissionAccess::default(),
                session: fixture.member.session.clone(),
                lease,
                amount: None,
                reply,
            })?);
            let fresh = MemberIngress::new(fixture.member.clone())?;
            assert_ne!(fresh.gate.identity, old.gate.identity);
            assert!(delivery.bind_member(fresh.clone()));
            let second = update(3)?;
            delivery.push(&second);

            delivery.settings_result(old.gate.identity, &first);
            delivery.close_settings_binding(old.gate.identity);
            delivery.mark_retiring(old.gate.identity);
            delivery.finish_retirement(old.gate.identity);
            drop(stale);
            let prepared = if failure {
                Err(SettingsPreparationError::InvalidSettings)
            } else {
                Ok(PreparedSettings::new(
                    RoomSettings::parse(RoomSettingsInput::defaults("Stale")?)?,
                    super::super::fake::FakeGame::new,
                ))
            };
            assert!(sender.send(prepared).is_ok());
            let revision = fixture.actor.revision;
            let completion = fixture.actor.wire_settings.wait().await;
            fixture.actor.complete_wire_settings(completion)?;

            assert_eq!(fixture.actor.settings.name(), "Unit");
            assert_eq!(fixture.actor.revision, revision);
            assert!(delivery.is_open());
            assert_eq!(delivery.pop(), Some(serde_json::to_string(&first)?));
            let rejection: ServerMessage =
                serde_json::from_str(&delivery.pop().ok_or("rejection")?)?;
            assert!(matches!(rejection, ServerMessage::CommandResult {
                command_id, revision, status: CommandStatus::Rejected { .. }, ..
            } if command_id == command(20) && revision.0 == rejected_revision));
            assert_eq!(delivery.pop(), Some(serde_json::to_string(&second)?));
            assert!(delivery.pop().is_none());
            assert_eq!(
                delivery
                    .membership(fresh.member.identity())
                    .ok_or("binding")?
                    .identity,
                fresh.gate.identity
            );
            drop(other);
            Ok(())
        })
        .catch_unwind()
        .await;
        cleanup(fixture, result).await?;
    }
    Ok(())
}

#[tokio::test]
async fn retiring_blocks_reader_and_rebind_until_exact_handoff_finishes() -> TestResult {
    let fixture = Fixture::new().await?;
    let result = AssertUnwindSafe(async {
        let delivery = sink(&fixture.member);
        let member = MemberIngress::new(fixture.member.clone())?;
        let frame = update(1)?;
        delivery.push(&frame);
        delivery.mark_retiring(member.gate.identity);
        assert!(delivery.pop().is_none());
        assert!(!delivery.bind_member(member.clone()));
        let different = crate::ws::ingress::IngressGate::new(
            member.gate.identity.room,
            member.gate.identity.player,
            u64::MAX,
        );
        let fresh = MemberIngress {
            member: member.member.clone(),
            gate: different,
        };
        assert!(!delivery.bind_member(fresh.clone()));
        delivery.finish_retirement(fresh.gate.identity);
        assert!(delivery.pop().is_none());
        assert!(delivery.is_open());

        delivery.finish_retirement(member.gate.identity);

        assert_eq!(delivery.pop(), Some(serde_json::to_string(&frame)?));
        assert!(!delivery.bind_member(member));
        assert!(delivery.is_open());
        Ok(())
    })
    .catch_unwind()
    .await;
    cleanup(fixture, result).await
}
