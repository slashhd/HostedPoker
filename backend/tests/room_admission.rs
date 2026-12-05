//! Real authenticated room creation and admission against one file-backed SQLite DB.

#[path = "support/database.rs"]
mod database;
#[path = "support/room_edges.rs"]
mod edges;
#[path = "support/room_races.rs"]
mod races;
#[path = "support/rooms.rs"]
mod support;

use openholdem_backend::{
    auth::{AuthError, Password},
    engine::money::ChipAmount,
    ws::{
        admission::{AdmissionError, CreateRoom, JoinRoom, JoinTarget},
        settings::{RoomSettings, RoomSettingsInput},
    },
};
use support::{Fixture, TestResult};

#[tokio::test]
async fn public_and_password_code_admission_assigns_exact_stacks() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let owner = fixture.register("Owner").await?;
    let guest = fixture.guest().await?;
    let public = fixture
        .registry
        .create(fixture.context(&owner), support::creation("Public", 6)?)
        .await?;
    let joined = fixture
        .registry
        .join(
            fixture.context(&guest),
            support::join(public.handle.identity()),
        )
        .await?;
    assert!(public.granted && joined.granted);
    assert!(public.handle.seat()?.admin);
    assert!(!joined.handle.seat()?.admin);
    assert_eq!(public.handle.seat()?.index, 0);
    assert_eq!(joined.handle.seat()?.index, 1);
    assert_eq!(joined.handle.seat()?.stack.value(), 2000);
    let inventory = joined
        .handle
        .seat()?
        .inventory
        .ok_or(AdmissionError::Room)?;
    assert_eq!(inventory.counts(), [20, 11, 1, 4, 3, 0]);
    let rejoin = fixture
        .registry
        .join(
            fixture.context(&guest),
            JoinRoom {
                buy_in: Some(ChipAmount::new(10_000)?),
                ..support::join(public.handle.identity())
            },
        )
        .await?;
    assert!(!rejoin.granted);
    assert_eq!(rejoin.handle.seat()?.stack.value(), 2000);
    assert_eq!(public.handle.occupancy()?, (2, ChipAmount::new(4000)?));
    let creator = fixture.guest().await?;
    let invitee = fixture.guest().await?;
    let mut input = RoomSettingsInput::defaults("Protected")?;
    input.custom = Some(vec![(100, 19), (1, 0), (25, 4)]);
    let protected = fixture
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
    let admitted = fixture
        .registry
        .join(
            fixture.context(&invitee),
            JoinRoom {
                target: JoinTarget::Code(protected.handle.code()?.to_owned()),
                password: Some(Password::room("room password")?),
                buy_in: None,
            },
        )
        .await?;
    let inventory = admitted
        .handle
        .seat()?
        .inventory
        .ok_or(AdmissionError::Room)?;
    assert_eq!(inventory.counts(), [0, 4, 19]);
    assert_eq!(admitted.handle.settings()?.bounds().minimum.value(), 2000);
    assert_eq!(admitted.handle.settings()?.bounds().maximum.value(), 2000);
    let users: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(admitted.handle.database()?.pool())
        .await?;
    assert_eq!(users, 1);
    assert_eq!(
        public
            .handle
            .database()?
            .pool()
            .connect_options()
            .get_filename(),
        protected
            .handle
            .database()?
            .pool()
            .connect_options()
            .get_filename()
    );
    assert_ne!(public.handle.code()?, protected.handle.code()?);
    assert_ne!(
        public.handle.identity().incarnation_id,
        protected.handle.identity().incarnation_id
    );
    fixture.close().await
}

#[tokio::test]
async fn wrong_password_full_room_duplicate_seat_and_room_limit_are_denied() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let owner = fixture.guest().await?;
    let member = fixture.guest().await?;
    let outsider = fixture.guest().await?;
    let mut request = support::creation("Locked", 2)?;
    request.password = Some(Password::room("room password")?);
    let room = fixture
        .registry
        .create(fixture.context(&owner), request)
        .await?;
    let target = JoinTarget::Code(room.handle.code()?.to_owned());
    let wrong = fixture
        .registry
        .join(
            fixture.context(&member),
            JoinRoom {
                target: target.clone(),
                password: Some(Password::room("wrong password")?),
                buy_in: None,
            },
        )
        .await;
    assert!(matches!(wrong, Err(AdmissionError::Password)));
    fixture
        .registry
        .join(
            fixture.context(&member),
            JoinRoom {
                target: target.clone(),
                password: Some(Password::room("room password")?),
                buy_in: None,
            },
        )
        .await?;
    assert!(matches!(
        fixture
            .registry
            .join(
                fixture.context(&outsider),
                JoinRoom {
                    target,
                    password: Some(Password::room("room password")?),
                    buy_in: None
                }
            )
            .await,
        Err(AdmissionError::Full)
    ));
    let other_owner = fixture.guest().await?;
    let other = fixture
        .registry
        .create(
            fixture.context(&other_owner),
            support::creation("Other", 2)?,
        )
        .await?;
    assert!(matches!(
        fixture
            .registry
            .join(
                fixture.context(&member),
                support::join(other.handle.identity())
            )
            .await,
        Err(AdmissionError::Auth(AuthError::Seated))
    ));
    fixture
        .registry
        .join(
            fixture.context(&outsider),
            support::join(other.handle.identity()),
        )
        .await?;
    assert_eq!(room.handle.occupancy()?, (2, ChipAmount::new(4000)?));
    for index in 2..128 {
        let token = fixture.guest().await?;
        let mut context = fixture.context(&token);
        context.address = support::address(index);
        fixture
            .registry
            .create(context, support::creation("Bounded", 2)?)
            .await?;
    }
    let token = fixture.guest().await?;
    assert!(matches!(
        fixture
            .registry
            .create(fixture.context(&token), support::creation("Overflow", 2)?)
            .await,
        Err(AdmissionError::RoomLimit)
    ));
    assert_eq!(
        fixture
            .registry
            .room_count(&fixture.service.authenticate(token.clone()).await?)?,
        128
    );
    fixture.close().await
}
