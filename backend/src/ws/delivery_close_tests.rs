use super::*;
use crate::{
    protocol::{dto::counts::V1, errors::ProtocolError},
    ws::{actor_tests::Fixture, ownership::OwnerState},
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn ack() -> ServerMessage {
    ServerMessage::CommandResult {
        protocol_version: V1,
        command_id: crate::engine::ids::CommandId::from_uuid(uuid::Uuid::nil()).into(),
        revision: Revision::new(1).into(),
        status: crate::protocol::events::CommandStatus::Accepted {},
    }
}

#[tokio::test]
async fn unknown_bound_delivery_drains_authorized_ack_only_on_intentional_marker() -> TestResult {
    let fixture = Fixture::new().await?;
    let delivery = Delivery::new(fixture.member.session.clone());
    assert!(delivery.bind(fixture.member.clone()));
    delivery.push(&ack());
    fixture.member.room.owner.lock().map_err(|_| "owner")?.state = OwnerState::IntentionalClosed {
        revision: Revision::new(1),
    };
    assert_eq!(delivery.pop(), Some(serde_json::to_string(&ack())?));
    assert!(delivery.is_open());
    assert!(matches!(
        delivery.pending.lock().map_err(|_| "pending")?.binding,
        Binding::Unbound
    ));
    fixture.close().await
}

#[tokio::test]
async fn closing_blocks_reader_until_atomic_terminal_and_retirement() -> TestResult {
    let fixture = Fixture::new().await?;
    let delivery = Delivery::new(fixture.member.session.clone());
    assert!(delivery.bind(fixture.member.clone()));
    delivery.push(&ack());
    delivery.mark_closing(fixture.member.identity());
    assert!(delivery.pop().is_none());
    fixture.member.room.owner.lock().map_err(|_| "owner")?.state = OwnerState::IntentionalClosed {
        revision: Revision::new(1),
    };
    assert!(delivery.pop().is_none());
    delivery.finish_close(fixture.member.identity(), Revision::new(1));
    delivery.push(&ServerMessage::Error {
        protocol_version: V1,
        error: ProtocolError::RoomUnavailable {},
    });
    assert_eq!(delivery.pop(), Some(serde_json::to_string(&ack())?));
    let terminal = delivery.pop().ok_or("terminal")?;
    assert!(matches!(
        serde_json::from_str::<ServerMessage>(&terminal)?,
        ServerMessage::RoomClosed { .. }
    ));
    assert!(matches!(
        serde_json::from_str::<ServerMessage>(&delivery.pop().ok_or("later frame")?)?,
        ServerMessage::Error { .. }
    ));
    assert!(delivery.is_open());
    fixture.close().await
}

#[tokio::test]
async fn stopped_or_missing_membership_never_drains_ack() -> TestResult {
    for stopped in [false, true] {
        let fixture = Fixture::new().await?;
        let delivery = Delivery::new(fixture.member.session.clone());
        assert!(delivery.bind(fixture.member.clone()));
        delivery.push(&ack());
        {
            let mut owner = fixture.member.room.owner.lock().map_err(|_| "owner")?;
            if stopped {
                owner.state = OwnerState::Stopped;
            } else if let OwnerState::Running { seats, .. } = &mut owner.state {
                seats.clear();
            }
            drop(owner);
        }
        assert!(delivery.pop().is_none());
        assert!(!delivery.is_open());
        fixture.close().await?;
    }
    Ok(())
}

#[tokio::test]
async fn poisoned_owner_marker_never_authorizes_queued_ack() -> TestResult {
    let fixture = Fixture::new().await?;
    let delivery = Delivery::new(fixture.member.session.clone());
    assert!(delivery.bind(fixture.member.clone()));
    delivery.push(&ack());
    std::thread::scope(|scope| {
        let poisoned = scope.spawn(|| {
            let Ok(mut owner) = fixture.member.room.owner.lock() else {
                return;
            };
            owner.state = OwnerState::IntentionalClosed {
                revision: Revision::new(1),
            };
            std::panic::resume_unwind(Box::new("intentional owner poison"));
        });
        assert!(poisoned.join().is_err());
    });
    assert!(delivery.pop().is_none());
    assert!(!delivery.is_open());
    fixture.close().await
}

#[tokio::test]
async fn terminal_overflow_or_poison_closes_only_the_affected_delivery() -> TestResult {
    let fixture = Fixture::new().await?;
    let slow = Delivery::new(fixture.member.session.clone());
    let poisoned = Delivery::new(fixture.member.session.clone());
    let healthy = Delivery::new(fixture.member.session.clone());
    for delivery in [&slow, &poisoned, &healthy] {
        assert!(delivery.bind(fixture.member.clone()));
    }
    for _ in 0..super::super::outbound::CAPACITY {
        slow.push(&ack());
    }
    healthy.push(&ack());
    std::thread::scope(|scope| {
        let poison = scope.spawn(|| {
            let Ok(_guard) = poisoned.pending.lock() else {
                return;
            };
            std::panic::resume_unwind(Box::new("intentional delivery poison"));
        });
        assert!(poison.join().is_err());
    });
    for delivery in [&slow, &poisoned, &healthy] {
        delivery.mark_closing(fixture.member.identity());
    }
    fixture.member.room.owner.lock().map_err(|_| "owner")?.state = OwnerState::IntentionalClosed {
        revision: Revision::new(1),
    };
    for delivery in [&slow, &poisoned, &healthy] {
        delivery.finish_close(fixture.member.identity(), Revision::new(1));
    }
    assert!(!slow.is_open());
    assert!(!poisoned.is_open());
    assert!(slow.pop().is_none() && poisoned.pop().is_none());
    assert_eq!(healthy.pop(), Some(serde_json::to_string(&ack())?));
    assert!(matches!(
        serde_json::from_str::<ServerMessage>(&healthy.pop().ok_or("terminal")?)?,
        ServerMessage::RoomClosed { .. }
    ));
    assert!(healthy.is_open());
    fixture.close().await
}

#[tokio::test]
async fn revoked_session_cannot_drain_intentional_terminal() -> TestResult {
    let fixture = Fixture::new().await?;
    let delivery = Delivery::new(fixture.member.session.clone());
    assert!(delivery.bind(fixture.member.clone()));
    delivery.push(&ack());
    delivery.mark_closing(fixture.member.identity());
    fixture.member.room.owner.lock().map_err(|_| "owner")?.state = OwnerState::IntentionalClosed {
        revision: Revision::new(1),
    };
    delivery.finish_close(fixture.member.identity(), Revision::new(1));
    fixture.close().await?;
    assert!(!delivery.is_open());
    assert!(delivery.pop().is_none());
    Ok(())
}
