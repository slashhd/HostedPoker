//! Password worker boundary regressions.
use openholdem_backend::auth::{AuthError, Password, PasswordHash, Passwords};

#[tokio::test]
async fn salts_and_bounded_phc_parameters_protect_passwords() -> Result<(), AuthError> {
    let first = Passwords::hash(Password::account("correct horse battery")?).await?;
    let second = Passwords::hash(Password::account("correct horse battery")?).await?;
    assert_ne!(first.expose(), second.expose());
    assert!(
        first
            .expose()
            .starts_with("$argon2id$v=19$m=19456,t=2,p=1$")
    );
    Passwords::verify(Password::account("correct horse battery")?, first).await?;
    assert!(
        Passwords::verify(Password::account("incorrect password")?, second)
            .await
            .is_err()
    );
    Ok(())
}

#[tokio::test]
async fn hostile_phc_costs_are_refused_before_hash_work() -> Result<(), AuthError> {
    let valid = Passwords::hash(Password::account("correct horse battery")?).await?;
    for value in [
        valid.expose().replace("m=19456", "m=4294967295"),
        valid.expose().replace("t=2", "t=4294967295"),
        valid.expose().replace("p=1", "p=8"),
        valid.expose().replace("argon2id", "argon2i"),
    ] {
        assert!(PasswordHash::parse(&value).is_err());
    }
    assert!(Password::account("too short").is_err());
    assert!(Password::room("12345678").is_ok());
    Ok(())
}
