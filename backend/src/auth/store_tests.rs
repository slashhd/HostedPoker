use super::{NewAccount, Rotation, reconcile, rotate};
use crate::{
    auth::{AuthError, Password, Passwords, Principal, SessionToken},
    db::Database,
    engine::ids::{PlayerId, UserId},
};

use crate::auth::test_database as database;

#[tokio::test]
async fn ambiguous_acknowledgement_requires_exact_durable_candidate()
-> Result<(), Box<dyn std::error::Error>> {
    let disk = database::TemporaryDatabase::new()?;
    let database = Database::open(&disk.path()).await?;
    let user_id: UserId = "00000000-0000-4000-8000-000000000001".parse()?;
    let player_id: PlayerId = "00000000-0000-4000-8000-000000000002".parse()?;
    let phc = Passwords::hash(Password::account("correct horse battery")?).await?;
    let mut change = Rotation {
        old: SessionToken::generate()?.hash(),
        candidate: SessionToken::generate()?.hash(),
        principal: Some(Principal::Registered {
            user_id,
            player_id,
            display_name: "Alice".to_owned(),
        }),
        account: Some(NewAccount {
            user_id,
            player_id,
            username: "alice".to_owned(),
            display_name: "Alice".to_owned(),
            phc: phc.expose().to_owned(),
        }),
    };
    rotate(database.pool(), &change, 1000).await?;
    reconcile(database.pool(), &change, 1000).await?;
    assert!(matches!(
        reconcile(database.pool(), &change, 1001).await,
        Err(AuthError::Unavailable)
    ));
    change.candidate = SessionToken::generate()?.hash();
    assert!(matches!(
        reconcile(database.pool(), &change, 1000).await,
        Err(AuthError::Unavailable)
    ));
    database.pool().close().await;
    Ok(())
}
