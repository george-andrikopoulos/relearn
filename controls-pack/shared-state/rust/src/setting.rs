//! `[R:a-stored-secret-is-never-read-back]`: a stored credential says whether it is set, and an answer cannot hold
//! more. A form's placeholder is not saved, and a new address needs the secret again.
//!
//! ```
//! use house_types::{finding::Secret, setting::{Change, Credential, SettingError}};
//! let new = Change::from_form(Some("not-a-real-one"))?;
//! let mail = Credential::unset("mail.example").change("mail.example", new)?;
//! assert!(mail.view().is_set());
//! assert_eq!(Change::from_form(Some("********")).err(), Some(SettingError::Placeholder));
//! let mail = mail.change("mail.example", Change::from_form(None)?)?;                  // no value: keep it
//! assert!(mail.view().is_set());
//! assert_eq!(mail.change("evil.example", Change::Keep).err(), Some(SettingError::AskAgain));
//! # Ok::<(), SettingError>(())
//! ```
//! An answer that is built from the view has nothing to leak:
//! ```compile_fail,E0599
//! # use house_types::setting::Credential;
//! let password = Credential::unset("mail.example").view().expose();
//! ```
//! ```compile_fail,E0277
//! # use house_types::setting::Credential;
//! let log = format!("{:?}", Credential::unset("mail.example"));
//! ```
use crate::finding::Secret;
use std::fmt;

/// A secret with the address it is sent to. It has no `Debug`, no `Display` and no way to serialize.
pub struct Credential {
    address: String,
    secret: Option<Secret>,
}

/// What an answer, an event or an export may say about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Set,
    NotSet,
}

impl View {
    #[must_use]
    pub fn is_set(self) -> bool {
        self == Self::Set
    }
}

/// What a write asks for.
pub enum Change {
    Keep,
    Clear,
    Set(Secret),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingError {
    /// The form sent back the stars that it was shown.
    Placeholder,
    /// The address changed and the secret was not given again.
    AskAgain,
}

impl fmt::Display for SettingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Placeholder => "the value is a placeholder and not a secret",
            Self::AskAgain => "the address changed: give the secret again",
        })
    }
}
impl std::error::Error for SettingError {}

impl Change {
    /// No value, or an empty one, keeps the stored secret. To clear it, somebody asks for [`Change::Clear`].
    ///
    /// # Errors
    /// When the value holds nothing but stars, dots or bullets.
    pub fn from_form(value: Option<&str>) -> Result<Self, SettingError> {
        match value.filter(|v| !v.is_empty()) {
            None => Ok(Self::Keep),
            Some(v) if v.chars().all(|c| "*•●.·xX".contains(c)) => {
                Err(SettingError::Placeholder)
            }
            Some(v) => Ok(Self::Set(Secret::new(v.to_owned()))),
        }
    }
}

impl Credential {
    #[must_use]
    pub fn unset(address: &str) -> Self {
        Self {
            address: address.to_owned(),
            secret: None,
        }
    }

    #[must_use]
    pub fn view(&self) -> View {
        if self.secret.is_some() {
            View::Set
        } else {
            View::NotSet
        }
    }

    /// # Errors
    /// When the stored secret would go to a new address.
    pub fn change(self, address: &str, change: Change) -> Result<Self, SettingError> {
        let secret = match change {
            Change::Set(new) => Some(new),
            Change::Clear => None,
            Change::Keep if self.secret.is_some() && address != self.address => {
                return Err(SettingError::AskAgain);
            }
            Change::Keep => self.secret,
        };
        Ok(Self {
            address: address.to_owned(),
            secret,
        })
    }

    /// For the one call that signs in: the secret, with the address it belongs to.
    #[must_use]
    pub fn for_sign_in(&self) -> Option<(&str, &Secret)> {
        Some((&self.address, self.secret.as_ref()?))
    }
}
