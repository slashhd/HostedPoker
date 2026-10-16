use super::*;
use std::net::Ipv4Addr;
use uuid::Uuid;

fn player(value: u32) -> PlayerId {
    PlayerId::from_uuid(Uuid::from_u128(u128::from(value)))
}
fn address(value: u32) -> IpAddr {
    IpAddr::V4(Ipv4Addr::from(value))
}

#[test]
fn creation_windows_enforce_principal_and_shared_ip_limits_and_expire() -> Result<(), AdmissionError>
{
    let mut limits = Limits::default();
    for _ in 0..3 {
        limits.creation(player(1), address(1))?;
    }
    assert!(matches!(
        limits.creation(player(1), address(2)),
        Err(AdmissionError::Limited)
    ));
    for index in 2..=126 {
        limits.creation(player(index), address(1))?;
    }
    assert!(matches!(
        limits.creation(player(127), address(1)),
        Err(AdmissionError::Limited)
    ));
    for value in limits.creators.values_mut() {
        value.start -= Duration::from_secs(600);
    }
    for value in limits.creation_ips.values_mut() {
        value.start -= Duration::from_secs(3600);
    }
    limits.creation(player(1), address(1))?;
    Ok(())
}

#[test]
fn password_burst_minute_and_bounded_bookkeeping_are_independent() -> Result<(), AdmissionError> {
    let mut limits = Limits::default();
    for index in 1..=20 {
        drop(limits.password(player(index), address(1))?);
    }
    assert!(matches!(
        limits.password(player(21), address(1)),
        Err(AdmissionError::Limited)
    ));
    for start in [21, 41] {
        limits
            .passwords
            .get_mut(&address(1))
            .ok_or(AdmissionError::Unavailable)?
            .updated -= Duration::from_secs(20);
        for index in start..start + 20 {
            drop(limits.password(player(index), address(1))?);
        }
    }
    limits
        .passwords
        .get_mut(&address(1))
        .ok_or(AdmissionError::Unavailable)?
        .updated -= Duration::from_secs(20);
    assert!(matches!(
        limits.password(player(61), address(1)),
        Err(AdmissionError::Limited)
    ));
    limits
        .passwords
        .get_mut(&address(1))
        .ok_or(AdmissionError::Unavailable)?
        .window
        .start -= Duration::from_secs(60);
    drop(limits.password(player(61), address(1))?);
    for index in 62..=8192 {
        drop(limits.password(player(index), address(index))?);
    }
    assert!(matches!(
        limits.password(player(8193), address(8193)),
        Err(AdmissionError::Limited)
    ));
    Ok(())
}

#[test]
fn in_flight_passwords_reserve_failure_budget_and_cancelled_attempts_release_it()
-> Result<(), AdmissionError> {
    let mut limits = Limits::default();
    let mut permits = Vec::new();
    for index in 1..=10 {
        permits.push(limits.password(player(1), address(index))?);
    }
    assert!(matches!(
        limits.password(player(1), address(11)),
        Err(AdmissionError::Limited)
    ));
    drop(permits.pop());
    permits.push(limits.password(player(1), address(11))?);
    while let Some(permit) = permits.pop() {
        permit.forget();
    }
    drop(permits);
    assert!(matches!(
        limits.password(player(1), address(12)),
        Err(AdmissionError::Limited)
    ));
    limits
        .failures
        .get_mut(&player(1))
        .ok_or(AdmissionError::Unavailable)?
        .0 -= Duration::from_secs(60);
    drop(limits.password(player(1), address(12))?);
    Ok(())
}
