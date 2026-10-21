use super::{NewAccount, Rotation, reconcile, rotate};
use crate::{
    auth::{AuthError, Password, Passwords, Principal, SessionToken},
    db::Database,
    engine::ids::{PlayerId, UserId},
};

use crate::auth::test_database as database;

#[test]
fn operational_metadata_errors_preserve_classification_when_sqlite_uses_extended_codes() {
    let codes = [
        "3", "5", "261", "517", "773", "6", "262", "518", "8", "264", "1032", "9", "10", "266",
        "13", "14", "15",
    ];
    for code in codes {
        let result = super::metadata_database_error(Some(code));
        assert_eq!(
            result,
            AuthError::MaintenanceUnavailable,
            "SQLite code {code}"
        );
    }
}

#[test]
fn integrity_and_unknown_metadata_errors_remain_fatal() {
    let codes = [
        Some("11"),
        Some("19"),
        Some("1811"),
        Some("26"),
        Some("1"),
        Some("garbled"),
        None,
    ];
    for code in codes {
        let result = super::metadata_database_error(code);
        assert_eq!(result, AuthError::Unavailable, "SQLite code {code:?}");
    }
}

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
