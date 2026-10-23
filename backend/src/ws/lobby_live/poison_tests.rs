use super::*;

fn poison(broker: &Arc<Broker>) {
    let broker = Arc::clone(broker);
    let panic = std::thread::spawn(move || {
        let _state = broker.state.lock().expect("initially healthy broker");
        panic!("deliberate broker poison");
    });
    assert!(panic.join().is_err());
}

#[tokio::test]
async fn take_closes_accepted_delivery_when_broker_is_poisoned() -> Result {
    let fixture = Fixture::new().await?;
    let delivery = Arc::new(Delivery::new(fixture.session.clone()));
    fixture.registry.register_lobby(command(1), &delivery)?;
    poison(&fixture.registry.lobby);

    let recipients = fixture.registry.lobby.take();
    let closed = !delivery.is_open();

    fixture.close().await.map(|()| {
        assert!(recipients.is_empty());
        assert!(
            closed,
            "accepted subscription remained open after poisoned take"
        );
    })
}

#[tokio::test]
async fn registration_closes_existing_delivery_when_broker_is_poisoned() -> Result {
    let fixture = Fixture::new().await?;
    let retained = Arc::new(Delivery::new(fixture.session.clone()));
    let incoming = Arc::new(Delivery::new(fixture.session.clone()));
    fixture.registry.register_lobby(command(1), &retained)?;
    poison(&fixture.registry.lobby);

    let result = fixture.registry.register_lobby(command(2), &incoming);
    let closed = !retained.is_open();

    fixture.close().await.map(|()| {
        assert!(matches!(result, Err(ProtocolError::Internal {})));
        assert!(
            closed,
            "poisoned registration stranded an accepted subscription"
        );
    })
}

#[tokio::test]
async fn completion_closes_inflight_and_retained_deliveries_when_broker_is_poisoned() -> Result {
    let fixture = Fixture::new().await?;
    let inflight = Arc::new(Delivery::new(fixture.session.clone()));
    let retained = Arc::new(Delivery::new(fixture.session.clone()));
    fixture.registry.register_lobby(command(1), &inflight)?;
    let recipients = fixture.registry.lobby.take();
    fixture.registry.register_lobby(command(2), &retained)?;
    poison(&fixture.registry.lobby);

    fixture.registry.lobby.complete(&recipients);
    let closed = (!inflight.is_open(), !retained.is_open());

    fixture.close().await.map(|()| {
        assert_eq!(
            closed,
            (true, true),
            "poisoned completion left accepted deliveries open"
        );
    })
}

#[tokio::test]
async fn failure_closes_inflight_and_retained_deliveries_when_broker_is_poisoned() -> Result {
    let fixture = Fixture::new().await?;
    let inflight = Arc::new(Delivery::new(fixture.session.clone()));
    let retained = Arc::new(Delivery::new(fixture.session.clone()));
    fixture.registry.register_lobby(command(1), &inflight)?;
    let recipients = fixture.registry.lobby.take();
    fixture.registry.register_lobby(command(2), &retained)?;
    poison(&fixture.registry.lobby);

    fixture.registry.lobby.fail(recipients);
    let closed = (!inflight.is_open(), !retained.is_open());

    fixture.close().await.map(|()| {
        assert_eq!(
            closed,
            (true, true),
            "poisoned failure left accepted deliveries open"
        );
    })
}
