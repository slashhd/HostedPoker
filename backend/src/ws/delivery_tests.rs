use super::Delivery;
use crate::{
    protocol::{dto::counts::V1, errors::ProtocolError, events::ServerMessage},
    ws::actor_tests::Fixture,
};
use std::{sync::mpsc, time::Duration};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[tokio::test]
async fn healthy_delivery_survives_when_producer_contends_with_writer() -> TestResult {
    let fixture = Fixture::new().await?;
    let delivery = Delivery::new(fixture.member.session.clone());
    let message = ServerMessage::Error {
        protocol_version: V1,
        error: ProtocolError::InvalidMessage {},
    };
    let pending = delivery.pending.lock().map_err(|_| "pending poisoned")?;
    let (started, starting) = mpsc::sync_channel(0);
    let (finished, completion) = mpsc::sync_channel(0);
    let open = std::thread::scope(|scope| -> Result<bool, &'static str> {
        let producer = scope.spawn(|| {
            started.send(()).map_err(|_| "test receiver")?;
            delivery.push(&message);
            finished
                .send(delivery.is_open())
                .map_err(|_| "test receiver")
        });
        starting.recv().map_err(|_| "producer started")?;
        let early = completion.recv_timeout(Duration::from_millis(100));
        drop(pending);
        let open = match early {
            Ok(open) => open,
            Err(_) => completion.recv().map_err(|_| "producer finished")?,
        };
        producer.join().map_err(|_| "producer joined")??;
        Ok(open)
    })?;
    assert_eq!(delivery.pop(), Some(serde_json::to_string(&message)?));
    fixture.close().await?;
    assert!(
        open,
        "ordinary mutex contention disconnected a healthy client"
    );
    Ok(())
}

#[tokio::test]
async fn healthy_binding_survives_when_pending_queue_is_contended() -> TestResult {
    let fixture = Fixture::new().await?;
    let delivery = Delivery::new(fixture.member.session.clone());
    let pending = delivery.pending.lock().map_err(|_| "pending poisoned")?;
    let (started, starting) = mpsc::sync_channel(0);
    let (finished, completion) = mpsc::sync_channel(0);
    let bound = std::thread::scope(|scope| -> Result<bool, &'static str> {
        let producer = scope.spawn(|| {
            started.send(()).map_err(|_| "test receiver")?;
            finished
                .send(delivery.bind(fixture.member.clone()))
                .map_err(|_| "test receiver")
        });
        starting.recv().map_err(|_| "producer started")?;
        let early = completion.recv_timeout(Duration::from_millis(100));
        drop(pending);
        let bound = match early {
            Ok(bound) => bound,
            Err(_) => completion.recv().map_err(|_| "binding finished")?,
        };
        producer.join().map_err(|_| "producer joined")??;
        Ok(bound)
    })?;
    fixture.close().await?;
    assert!(
        bound,
        "ordinary mutex contention rejected an authorized binding"
    );
    Ok(())
}

#[tokio::test]
async fn slow_delivery_closes_when_critical_queue_overflows() -> TestResult {
    let fixture = Fixture::new().await?;
    let slow = Delivery::new(fixture.member.session.clone());
    let healthy = Delivery::new(fixture.member.session.clone());
    let message = ServerMessage::Error {
        protocol_version: V1,
        error: ProtocolError::InvalidMessage {},
    };
    for _ in 0..super::super::outbound::CAPACITY {
        slow.push(&message);
    }
    assert!(slow.is_open());
    slow.push(&message);
    assert!(!slow.is_open());
    healthy.push(&message);
    assert_eq!(healthy.pop(), Some(serde_json::to_string(&message)?));
    fixture.close().await
}

#[tokio::test]
async fn poisoned_pending_state_closes_delivery_when_publishing() -> TestResult {
    let fixture = Fixture::new().await?;
    let delivery = Delivery::new(fixture.member.session.clone());
    std::thread::scope(|scope| {
        let poison = scope.spawn(|| {
            let Ok(_pending) = delivery.pending.lock() else {
                return;
            };
            std::panic::resume_unwind(Box::new("intentional pending-state poison"));
        });
        assert!(poison.join().is_err());
    });
    delivery.push(&ServerMessage::Error {
        protocol_version: V1,
        error: ProtocolError::InvalidMessage {},
    });
    let open = delivery.is_open();
    fixture.close().await?;
    assert!(!open);
    Ok(())
}
