use super::support::{self, Fixture, TestResult};
use openholdem_backend::{
    auth::AuthError,
    engine::money::ChipAmount,
    ws::{
        admission::{AdmissionError, CreateRoom},
        settings::{RoomSettings, RoomSettingsInput},
    },
};

#[tokio::test]
async fn simultaneous_wrong_passwords_cannot_overrun_principal_failure_budget() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let owner = fixture.guest().await?;
    let attacker = fixture.guest().await?;
    let mut request = support::creation("Password race", 2)?;
    request.password = Some(openholdem_backend::auth::Password::room("room password")?);
    let room = fixture
        .registry
        .create(fixture.context(&owner), request)
        .await?;
    let mut jobs = tokio::task::JoinSet::new();
    for _ in 0..16 {
        let registry = fixture.registry.clone();
        let context = fixture.context(&attacker);
        let mut request = support::join(room.handle.identity());
        request.password = Some(openholdem_backend::auth::Password::room("wrong password")?);
        jobs.spawn(async move { registry.join(context, request).await });
    }
    let mut passwords = 0;
    let mut limited = 0;
    while let Some(result) = jobs.join_next().await {
        match result? {
            Err(AdmissionError::Password) => passwords += 1,
            Err(AdmissionError::Limited) => limited += 1,
            result => return Err(format!("unexpected password race {result:?}").into()),
        }
    }
    assert_eq!((passwords, limited), (10, 6));
    assert_eq!(room.handle.occupancy()?.0, 1);
    fixture.service.mutate(support::logout(&attacker)?).await?;
    fixture.close().await
}

#[tokio::test]
async fn concurrent_full_room_and_global_seat_claims_never_leak_grants() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let creator = fixture.guest().await?;
    let first = fixture.guest().await?;
    let second = fixture.guest().await?;
    let room = fixture
        .registry
        .create(fixture.context(&creator), support::creation("Race", 2)?)
        .await?;
    let (left, right) = tokio::join!(
        fixture.registry.join(
            fixture.context(&first),
            support::join(room.handle.identity())
        ),
        fixture.registry.join(
            fixture.context(&second),
            support::join(room.handle.identity())
        )
    );
    let loser = match (left, right) {
        (Ok(joined), Err(AdmissionError::Full)) => {
            assert!(joined.granted);
            second
        }
        (Err(AdmissionError::Full), Ok(joined)) => {
            assert!(joined.granted);
            first
        }
        result => return Err(format!("unexpected race {result:?}").into()),
    };
    assert_eq!(room.handle.occupancy()?, (2, ChipAmount::new(4000)?));
    fixture.service.mutate(support::logout(&loser)?).await?;
    let owner_a = fixture.guest().await?;
    let owner_b = fixture.guest().await?;
    let contender = fixture.guest().await?;
    let room_a = fixture
        .registry
        .create(fixture.context(&owner_a), support::creation("A", 2)?)
        .await?;
    let room_b = fixture
        .registry
        .create(fixture.context(&owner_b), support::creation("B", 2)?)
        .await?;
    let (left, right) = tokio::join!(
        fixture.registry.join(
            fixture.context(&contender),
            support::join(room_a.handle.identity())
        ),
        fixture.registry.join(
            fixture.context(&contender),
            support::join(room_b.handle.identity())
        )
    );
    assert!(matches!(
        (left, right),
        (Ok(_), Err(AdmissionError::Auth(AuthError::Seated)))
            | (Err(AdmissionError::Auth(AuthError::Seated)), Ok(_))
    ));
    assert_eq!(
        room_a.handle.occupancy()?.0 + room_b.handle.occupancy()?.0,
        3
    );
    fixture.close().await
}

#[tokio::test]
async fn concurrent_same_room_rejoins_grant_once_at_exact_circulation_cap() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let owner = fixture.guest().await?;
    let mut input = RoomSettingsInput::defaults("Cap")?;
    input.seats = 10;
    input.bounds.minimum = ChipAmount::new(100_000)?;
    input.bounds.starting = ChipAmount::new(100_000)?;
    input.bounds.maximum = ChipAmount::new(100_000)?;
    let room = fixture
        .registry
        .create(
            fixture.context(&owner),
            CreateRoom {
                hidden: false,
                settings: RoomSettings::parse(input)?,
                password: None,
            },
        )
        .await?;
    let guest = fixture.guest().await?;
    let (left, right) = tokio::try_join!(
        fixture.registry.join(
            fixture.context(&guest),
            support::join(room.handle.identity())
        ),
        fixture.registry.join(
            fixture.context(&guest),
            support::join(room.handle.identity())
        )
    )?;
    assert_ne!(left.granted, right.granted);
    assert_eq!(left.handle.seat()?.index, right.handle.seat()?.index);
    let mut jobs = tokio::task::JoinSet::new();
    for _ in 0..9 {
        let token = fixture.guest().await?;
        let registry = fixture.registry.clone();
        let context = fixture.context(&token);
        let request = support::join(room.handle.identity());
        jobs.spawn(async move { registry.join(context, request).await });
    }
    let mut grants = 0;
    let mut full = 0;
    while let Some(result) = jobs.join_next().await {
        match result? {
            Ok(admission) => {
                assert!(admission.granted);
                assert_eq!(
                    admission
                        .handle
                        .seat()?
                        .inventory
                        .ok_or(AdmissionError::Room)?
                        .value()
                        .value(),
                    100_000
                );
                grants += 1;
            }
            Err(AdmissionError::Full) => full += 1,
            Err(error) => return Err(error.into()),
        }
    }
    assert_eq!((grants, full), (8, 1));
    assert_eq!(room.handle.occupancy()?, (10, ChipAmount::new(1_000_000)?));
    fixture.close().await
}
