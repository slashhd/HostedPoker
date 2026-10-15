//! Cookie, origin and bounded input contracts.
use openholdem_backend::auth::{
    DisplayName, RequestPolicy, SessionToken, TransportSecurity, Username,
};

#[test]
fn cookies_follow_explicit_deployment_mode() -> Result<(), Box<dyn std::error::Error>> {
    let token = SessionToken::parse(&"a".repeat(64))?;
    let https = RequestPolicy::new("https://poker.example", TransportSecurity::Https)?;
    assert_eq!(
        https.cookie(&token),
        format!(
            "__Host-openholdem={}; Path=/; HttpOnly; SameSite=Strict; Secure",
            token.expose()
        )
    );
    assert_eq!(
        https.clear_cookie(),
        "__Host-openholdem=; Max-Age=0; Path=/; HttpOnly; SameSite=Strict; Secure"
    );
    let lan = RequestPolicy::new(
        "http://192.168.1.2:8080",
        TransportSecurity::ExplicitLanHttp,
    )?;
    assert_eq!(
        lan.cookie(&token),
        format!(
            "openholdem={}; Path=/; HttpOnly; SameSite=Strict",
            token.expose()
        )
    );
    assert!(lan.warning().is_some());
    assert!(https.warning().is_none());
    assert!(
        RequestPolicy::new("https://poker.example", TransportSecurity::ExplicitLanHttp).is_err()
    );
    for origin in [
        "null",
        "https://poker.example.evil",
        "https://poker.example:443",
        "https://poker.example/",
    ] {
        assert!(https.check_origin(origin).is_err());
    }
    Ok(())
}

#[test]
fn credentials_and_headers_never_print_secrets() -> Result<(), Box<dyn std::error::Error>> {
    let token = SessionToken::parse(&"a".repeat(64))?;
    assert!(!format!("{token:?}").contains(token.expose()));
    assert!(!format!("{:?}", token.csrf()).contains(token.csrf().expose()));
    assert!(Username::parse("a b").is_err());
    assert!(Username::parse("éname").is_err());
    assert!(DisplayName::parse("line\nbreak").is_err());
    Ok(())
}
