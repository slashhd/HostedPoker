use super::{admission::AdmissionError, wire_settings::SettingsPreparationError};
use crate::{
    auth::{AuthError, Password, PasswordHash, Passwords},
    protocol::dto::access::{PasswordUpdate, RoomAccess, RoomAccessUpdate},
};
use std::sync::Arc;
use zeroize::Zeroizing;

#[derive(Debug, Default)]
pub(super) struct AccessPolicy {
    pub hidden: bool,
    pub password: Option<Arc<PasswordHash>>,
}

#[derive(Debug, Default)]
pub(super) struct AdmissionAccess {
    pub by_code: bool,
    pub password: Option<Arc<PasswordHash>>,
}

impl AccessPolicy {
    pub fn check(&self, proof: &AdmissionAccess) -> Result<(), AdmissionError> {
        if self.hidden && !proof.by_code {
            return Err(AdmissionError::Room);
        }
        if let Some(current) = &self.password
            && !proof
                .password
                .as_ref()
                .is_some_and(|verified| Arc::ptr_eq(current, verified))
        {
            return Err(AdmissionError::Password);
        }
        Ok(())
    }

    pub fn view(&self, code: &str) -> RoomAccess {
        RoomAccess {
            code: code.to_owned(),
            hidden: self.hidden,
            locked: self.password.is_some(),
        }
    }

    pub fn apply(&mut self, update: PreparedAccess) {
        self.hidden = update.hidden;
        match update.password {
            PreparedPassword::Keep => {}
            PreparedPassword::Replace(password) => self.password = password,
        }
    }
}

pub(super) struct AccessUpdate {
    hidden: bool,
    password: PasswordEdit,
}

enum PasswordEdit {
    Keep,
    Remove,
    Set(Password),
}

pub(super) struct PreparedAccess {
    hidden: bool,
    password: PreparedPassword,
}

enum PreparedPassword {
    Keep,
    Replace(Option<Arc<PasswordHash>>),
}

impl AccessUpdate {
    pub fn parse(update: RoomAccessUpdate) -> Result<Self, SettingsPreparationError> {
        let password = match update.password {
            PasswordUpdate::Keep {} => PasswordEdit::Keep,
            PasswordUpdate::Remove {} => PasswordEdit::Remove,
            PasswordUpdate::Set { value } => {
                let value = Zeroizing::new(value);
                PasswordEdit::Set(
                    Password::room(&value)
                        .map_err(|_| SettingsPreparationError::InvalidPassword)?,
                )
            }
        };
        Ok(Self {
            hidden: update.hidden,
            password,
        })
    }

    pub async fn prepare(self) -> Result<PreparedAccess, SettingsPreparationError> {
        let password = match self.password {
            PasswordEdit::Keep => PreparedPassword::Keep,
            PasswordEdit::Remove => PreparedPassword::Replace(None),
            PasswordEdit::Set(password) => {
                let hash = Passwords::hash(password)
                    .await
                    .map_err(|error| match error {
                        AuthError::Limited => SettingsPreparationError::Busy,
                        _ => SettingsPreparationError::Internal,
                    })?;
                PreparedPassword::Replace(Some(Arc::new(hash)))
            }
        };
        Ok(PreparedAccess {
            hidden: self.hidden,
            password,
        })
    }
}
