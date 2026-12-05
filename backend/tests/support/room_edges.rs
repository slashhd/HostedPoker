use super::support::{self, Fixture, TestResult};
use openholdem_backend::{
    auth::{AuthError, Password, SessionToken},
    engine::money::ChipAmount,
    ws::{
        admission::{AdmissionError, CreateRoom, JoinRoom, JoinTarget},
        settings::{RoomSettings, RoomSettingsInput},
    },
};

#[tokio::test]
async fn malformed_codes_buy_ins_and_unauthenticated_grants_are_denied() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let owner = fixture.guest().await?;
    let guest = fixture.guest().await?;
    let room = fixture
        .registry
        .create(fixture.context(&owner), support::creation("Valid", 6)?)
        .await?;
    for code in [
        "",
        "ABCDEFG",
        "ABCDEFGHI",
        "abcdefgh",
        "ABCD0O1I",
        "ZZZZZZZZ",
    ] {
        assert!(matches!(
            fixture
                .registry
                .join(
                    fixture.context(&guest),
                    JoinRoom {
                        target: JoinTarget::Code(code.to_owned()),
                        password: None,
                        buy_in: None
                    }
                )
                .await,
            Err(AdmissionError::Room)
        ));
    }
    let mut stale = room.handle.identity();
    stale.incarnation_id = uuid::Uuid::nil();
    assert!(matches!(
        fixture
            .registry
            .join(fixture.context(&guest), support::join(stale))
            .await,
        Err(AdmissionError::Room)
    ));
    for amount in [0, 999, 10_001, 100_001] {
        assert!(matches!(
            fixture
                .registry
                .join(
                    fixture.context(&guest),
                    JoinRoom {
                        buy_in: Some(ChipAmount::new(amount)?),
                        ..support::join(room.handle.identity())
                    }
                )
                .await,
            Err(AdmissionError::Chips(_))
        ));
    }
    let forged = SessionToken::parse(&"0".repeat(64))?;
    assert!(matches!(
        fixture
            .registry
            .join(
                fixture.context(&forged),
                support::join(room.handle.identity())
            )
            .await,
        Err(AdmissionError::Auth(AuthError::Session))
    ));
    let bootstrap = fixture
        .service
        .session(None, support::address(1000))
        .await?;
    assert!(matches!(
        fixture
            .registry
            .create(
                fixture.context(&bootstrap.token),
                support::creation("Anonymous", 2)?
            )
            .await,
        Err(AdmissionError::Auth(AuthError::Session))
    ));
    assert_eq!(room.handle.occupancy()?, (1, ChipAmount::new(2000)?));
    fixture.service.mutate(support::logout(&guest)?).await?;
    fixture.close().await
}

#[tokio::test]
async fn numeric_buy_in_and_password_id_rejoin_keep_original_inventory() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let creator = fixture.guest().await?;
    let guest = fixture.guest().await?;
    let mut input = RoomSettingsInput::defaults("Numeric")?;
    input.visuals = false;
    let room = fixture
        .registry
        .create(
            fixture.context(&creator),
            CreateRoom {
                hidden: false,
                settings: RoomSettings::parse(input)?,
                password: Some(Password::room("room password")?),
            },
        )
        .await?;
    let joined = fixture
        .registry
        .join(
            fixture.context(&guest),
            JoinRoom {
                password: Some(Password::room("room password")?),
                buy_in: Some(ChipAmount::new(1000)?),
                ..support::join(room.handle.identity())
            },
        )
        .await?;
    assert_eq!(joined.handle.seat()?.stack.value(), 1000);
    assert!(joined.handle.seat()?.inventory.is_none());
    assert!(room.handle.seat()?.inventory.is_none());
    assert!(matches!(
        fixture
            .registry
            .join(
                fixture.context(&guest),
                support::join(room.handle.identity())
            )
            .await,
        Err(AdmissionError::Password)
    ));
    assert_eq!(room.handle.occupancy()?, (2, ChipAmount::new(3000)?));
    let debug = format!("{room:?}");
    assert!(!debug.contains("argon2") && !debug.contains("room password"));
    assert!(matches!(
        fixture.service.mutate(support::logout(&guest)?).await,
        Err(AuthError::Seated)
    ));
    fixture.runtime.shutdown().await?;
    assert!(joined.handle.seat().is_err());
    fixture.database.pool().close().await;
    drop(fixture);
    Ok(())
}

#[tokio::test]
async fn principal_creation_and_password_failure_budgets_are_enforced() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let creator = fixture.guest().await?;
    let guest = fixture.guest().await?;
    let mut request = support::creation("Locked", 2)?;
    request.password = Some(Password::room("room password")?);
    let room = fixture
        .registry
        .create(fixture.context(&creator), request)
        .await?;
    for _ in 0..2 {
        assert!(matches!(
            fixture
                .registry
                .create(
                    fixture.context(&creator),
                    support::creation("Duplicate", 2)?
                )
                .await,
            Err(AdmissionError::Auth(AuthError::Seated))
        ));
    }
    assert!(matches!(
        fixture
            .registry
            .create(fixture.context(&creator), support::creation("Rate", 2)?)
            .await,
        Err(AdmissionError::Limited)
    ));
    for _ in 0..10 {
        assert!(matches!(
            fixture
                .registry
                .join(
                    fixture.context(&guest),
                    support::join(room.handle.identity())
                )
                .await,
            Err(AdmissionError::Password)
        ));
    }
    assert!(matches!(
        fixture
            .registry
            .join(
                fixture.context(&guest),
                JoinRoom {
                    password: Some(Password::room("room password")?),
                    ..support::join(room.handle.identity())
                }
            )
            .await,
        Err(AdmissionError::Limited)
    ));
    assert_eq!(room.handle.occupancy()?, (1, ChipAmount::new(2000)?));
    fixture.close().await
}
