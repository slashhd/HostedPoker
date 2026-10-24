use super::{
    custom,
    fixture::{Fixture, Result, creation, join},
};
use openholdem_backend::ws::{
    admission::AdmissionError, commands::ActorError, nlhe::NlheAdapter, runtime::RuntimeError,
};

#[tokio::test]
async fn foreign_non_admin_other_seat_and_stopped_requests_preserve_configuration() -> Result {
    let mut fixture = Fixture::new().await?;
    let token = fixture.guest().await?;
    let created = fixture
        .rooms
        .create(fixture.context(&token), creation("Unchanged")?)
        .await?;
    let member = &created.admission.handle;
    let mut foreign = Fixture::new().await?;
    let settings = custom(4, true)?;
    assert!(matches!(
        foreign
            .rooms
            .update_settings(&created.actor, member, settings)
            .await,
        Err(RuntimeError::Admission(AdmissionError::Room))
    ));
    let other_token = fixture.guest().await?;
    let other = fixture
        .rooms
        .create(fixture.context(&other_token), creation("Other")?)
        .await?;
    let settings = custom(4, true)?;
    assert!(matches!(
        fixture
            .rooms
            .update_settings(&created.actor, &other.admission.handle, settings)
            .await,
        Err(RuntimeError::Actor(ActorError::Forbidden))
    ));
    let guest = fixture.guest().await?;
    let joined = fixture
        .rooms
        .join(fixture.context(&guest), join(member.identity()))
        .await?;
    let before = created.actor.snapshot::<NlheAdapter>(member).await?;
    for (requester, admin) in [(&joined.handle, false), (member, true)] {
        let settings = custom(4, false)?;
        let denied = fixture
            .rooms
            .update_settings(&created.actor, requester, settings)
            .await;
        match (admin, denied) {
            (true, Err(RuntimeError::Actor(ActorError::Engine(_))))
            | (false, Err(RuntimeError::Actor(ActorError::Forbidden))) => {}
            (_, result) => return Err(format!("unexpected settings result: {result:?}").into()),
        }
        let after = created.actor.snapshot::<NlheAdapter>(member).await?;
        assert_eq!(after.revision, before.revision);
        assert_eq!(after.view, before.view);
        assert_eq!(member.settings()?.name(), "Unchanged");
        assert_eq!(member.occupancy()?.1.value(), 4000);
    }
    fixture.owner.shutdown().await?;
    let settings = custom(4, true)?;
    assert!(matches!(
        fixture
            .rooms
            .update_settings(&created.actor, member, settings)
            .await,
        Err(RuntimeError::Stopped)
    ));
    assert_eq!(member.settings()?.name(), "Unchanged");
    foreign.close().await?;
    drop(foreign);
    fixture.close().await
}
