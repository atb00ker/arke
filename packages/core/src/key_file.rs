use std::fmt;
use std::str::FromStr;

use age::pq;
use age::secrecy::{ExposeSecret, SecretString};

use crate::check_code::check_code;
use crate::error::{Error, Result};
use crate::open::{Secret, needed_text, open_text};
use crate::password::{Effort, Password};
use crate::protect::{Protection, protect_text};

/// Opens everything that was protected with its [`Lock`]. Keep it secret and keep a copy: without
/// it, that content is gone.
pub struct KeyFile(pub(crate) pq::Identity);

impl KeyFile {
    pub fn generate() -> Self {
        Self(pq::Identity::generate())
    }

    /// Reads the text of a key file. The password is needed when the file was saved with one.
    pub fn parse(text: &str, password: Option<&Password>) -> Result<Self> {
        let plain = open_key(text, password)?;
        let mut lines = plain
            .expose_secret()
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'));
        let (Some(key), None) = (lines.next(), lines.next()) else {
            return Err(Error::NotKeyFile);
        };
        key.parse().map(Self).map_err(|_| Error::NotKeyFile)
    }

    /// The text to save. With a password, someone who finds the file still cannot use it.
    pub fn export(&self, password: Option<&Password>) -> Result<SecretString> {
        let text = format!(
            "# Arke key file. Keep it secret and keep a copy.\n# Lock: {}\n{}\n",
            self.lock(),
            self.0.to_string().expose_secret()
        );
        close_key(text.into(), password)
    }

    /// The matching lock, to give to anyone who wants to protect something for this key file.
    pub fn lock(&self) -> Lock {
        Lock(self.0.to_public())
    }
}

impl fmt::Debug for KeyFile {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("KeyFile(..)")
    }
}

/// The public half of a [`KeyFile`]. It can only protect, never open, so it is safe to share.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Lock(pub(crate) pq::Recipient);

impl Lock {
    /// Digits to compare with the owner of the lock, because the lock itself is too long to read
    /// out. A lock that somebody swapped on the way has other digits.
    pub fn check_code(&self) -> String {
        check_code(&self.to_string())
    }
}

impl fmt::Display for Lock {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl FromStr for Lock {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        text.trim().parse().map(Self).map_err(|_| Error::NotLock)
    }
}

/// Opens the text of a secret key that may have been saved with a password. Arke saves keys with
/// the default effort, so a key that asks for more is refused.
pub(crate) fn open_key(text: &str, password: Option<&Password>) -> Result<SecretString> {
    match needed_text(text) {
        Ok(_) => {
            let secret = Secret::Password {
                password: password.ok_or(Error::PasswordNeeded)?.clone(),
                limit: Effort::default(),
            };
            open_text(text, &secret).map(SecretString::from)
        }
        Err(Error::NotProtected) => Ok(text.into()),
        Err(error) => Err(error),
    }
}

pub(crate) fn close_key(text: SecretString, password: Option<&Password>) -> Result<SecretString> {
    match password {
        Some(password) => protect_text(text.expose_secret(), &Protection::from(password.clone()))
            .map(SecretString::from),
        None => Ok(text),
    }
}
