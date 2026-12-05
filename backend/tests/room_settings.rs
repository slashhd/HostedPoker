//! Checked room-setting boundaries before asynchronous admission work.
use openholdem_backend::{
    auth::Password,
    engine::money::ChipAmount,
    ws::settings::{RoomSettings, RoomSettingsInput},
};

#[test]
fn malformed_settings_and_passwords_are_rejected() -> Result<(), Box<dyn std::error::Error>> {
    for name in [String::new(), "x".repeat(65), "nul\0name".to_owned()] {
        assert!(RoomSettings::parse(RoomSettingsInput::defaults(&name)?).is_err());
    }
    for seats in [0, 1, 11, u32::MAX] {
        let mut input = RoomSettingsInput::defaults("Bad capacity")?;
        input.seats = seats;
        assert!(RoomSettings::parse(input).is_err());
    }
    for timer in [0, 601, u32::MAX] {
        let mut input = RoomSettingsInput::defaults("Bad timeout")?;
        input.timer_seconds = timer;
        assert!(RoomSettings::parse(input).is_err());
    }
    for field in 0..5 {
        let mut input = RoomSettingsInput::defaults("Bad amounts")?;
        match field {
            0 => input.bounds.small_blind = ChipAmount::ZERO,
            1 => input.bounds.big_blind = input.bounds.small_blind,
            2 => input.bounds.minimum = ChipAmount::new(19)?,
            3 => input.bounds.starting = ChipAmount::new(10_001)?,
            _ => input.bounds.maximum = ChipAmount::new(100_001)?,
        }
        assert!(RoomSettings::parse(input).is_err());
    }
    for template in [
        vec![(5, 400)],
        vec![(1, 0), (25, 1)],
        vec![(1, 1), (1, 1999)],
        vec![(1, 0), (0, 2000)],
    ] {
        let mut input = RoomSettingsInput::defaults("Bad chips")?;
        input.custom = Some(template);
        assert!(RoomSettings::parse(input).is_err());
    }
    for password in ["short".to_owned(), "x".repeat(129), "password\0".to_owned()] {
        assert!(Password::room(&password).is_err());
    }
    Ok(())
}

#[test]
fn whole_second_timeouts_preserve_the_configured_duration() -> Result<(), Box<dyn std::error::Error>>
{
    assert_eq!(
        RoomSettings::parse(RoomSettingsInput::defaults("Default timeout")?)?.timer_seconds(),
        30
    );
    for seconds in [1, 14, 15, 16, 30, 45, 60, 61, 600] {
        let mut input = RoomSettingsInput::defaults("Configured timeout")?;
        input.timer_seconds = seconds;

        let settings = RoomSettings::parse(input)?;

        assert_eq!(settings.timer_seconds(), seconds);
    }
    Ok(())
}
