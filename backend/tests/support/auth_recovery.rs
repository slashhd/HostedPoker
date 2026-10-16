use super::support::{Fixture, IP, TestResult, login, register, request};
use openholdem_backend::auth::{AuthError, DisplayName, Mutation, Password, Principal, Username};

#[tokio::test]
async fn fresh_device_login_recovers_registered_identity_and_shares_held_seat() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let bootstrap = fixture.service.session(None, IP).await?;
    let account = fixture
        .service
        .mutate(request(&bootstrap.token, register()?)?)
        .await?;
    let original = fixture.service.authenticate(account.token.clone()).await?;
    let room = "00000000-0000-4000-8000-000000000001".parse()?;
    let other_room = "00000000-0000-4000-8000-000000000002".parse()?;
    let held = fixture
        .service
        .reserve_seat(account.token.clone(), room)
        .await?;
    let device = fixture.service.session(None, IP).await?;

    let recovered = fixture
        .service
        .mutate(request(&device.token, login()?)?)
        .await?;

    assert_eq!(recovered.principal, account.principal);
    let restored = fixture
        .service
        .authenticate(recovered.token.clone())
        .await?;
    assert_eq!(
        restored.principal().player_id(),
        original.principal().player_id()
    );
    match (restored.principal(), original.principal()) {
        (
            Principal::Registered {
                user_id: recovered_id,
                ..
            },
            Principal::Registered {
                user_id: original_id,
                ..
            },
        ) => {
            assert_eq!(recovered_id, original_id);
        }
        (Principal::Guest { .. }, _) | (_, Principal::Guest { .. }) => {
            return Err(AuthError::Session.into());
        }
    }
    assert!(original.is_valid());
    assert!(
        fixture
            .service
            .authenticate(account.token.clone())
            .await?
            .is_valid()
    );
    assert!(matches!(
        fixture
            .service
            .mutate(request(&device.token, Mutation::Guest)?)
            .await,
        Err(AuthError::Session)
    ));
    let shared = fixture
        .service
        .reserve_seat(recovered.token.clone(), room)
        .await?;
    assert_eq!(shared.principal(), held.principal());
    assert_eq!(shared.room(), held.room());
    assert!(matches!(
        fixture
            .service
            .reserve_seat(recovered.token.clone(), other_room)
            .await,
        Err(AuthError::Seated)
    ));
    drop(shared);
    assert!(matches!(
        fixture
            .service
            .reserve_seat(account.token.clone(), other_room)
            .await,
        Err(AuthError::Seated)
    ));
    let shared = fixture.service.reserve_seat(recovered.token, room).await?;
    drop(held);
    assert!(matches!(
        fixture
            .service
            .reserve_seat(account.token.clone(), other_room)
            .await,
        Err(AuthError::Seated)
    ));
    drop(shared);
    let released = fixture
        .service
        .reserve_seat(account.token, other_room)
        .await?;
    assert_eq!(released.room(), other_room);
    fixture.close().await
}

#[tokio::test]
async fn seated_source_cannot_switch_to_another_registered_account() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let bootstrap = fixture.service.session(None, IP).await?;
    let account = fixture
        .service
        .mutate(request(&bootstrap.token, register()?)?)
        .await?;
    let other = fixture.service.session(None, IP).await?;
    let other = fixture
        .service
        .mutate(request(
            &other.token,
            Mutation::Register {
                username: Username::parse("Bob_02")?,
                display_name: DisplayName::parse("Bob")?,
                password: Password::account("another correct password")?,
            },
        )?)
        .await?;
    let lease = fixture.service.authenticate(account.token.clone()).await?;
    let room = "00000000-0000-4000-8000-000000000001".parse()?;
    let seat = fixture
        .service
        .reserve_seat(account.token.clone(), room)
        .await?;

    let switched = fixture
        .service
        .mutate(request(
            &account.token,
            Mutation::Login {
                username: Username::parse("Bob_02")?,
                password: Password::account("another correct password")?,
            },
        )?)
        .await;

    assert!(matches!(switched, Err(AuthError::Seated)));
    assert!(lease.is_valid());
    assert!(fixture.service.authenticate(other.token).await?.is_valid());
    assert_eq!(Some(seat.principal()), account.principal.as_ref());
    fixture.close().await
}
