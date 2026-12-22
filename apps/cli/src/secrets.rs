//! Passwords and the files keys are kept in.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use arke::{ExposeSecret, Password, SecretString};
use tempfile::Builder;

use crate::arguments::PasswordSource;
use crate::error::{Error, Result};

impl PasswordSource {
    /// The password of something that exists.
    pub fn existing(&self, question: &str) -> Result<Password> {
        match &self.password_file {
            Some(path) => read(path),
            None => ask(question),
        }
    }

    /// A new password. An empty answer makes a strong one and shows it.
    pub fn new_password(&self) -> Result<Password> {
        if let Some(path) = &self.password_file {
            return read(path);
        }
        let password = ask("New password (press Enter to get a strong one): ")?;
        if password.expose().is_empty() {
            let password = Password::generate();
            writeln!(
                io::stderr(),
                "Your password is: {}\nWrite it down. Nobody can recover the content without it.",
                password.expose()
            )?;
            return Ok(password);
        }
        if !password.is_strong() {
            return Err(arke::Error::WeakPassword.into());
        }
        if ask("Same password again: ")?.expose() != password.expose() {
            return Err(Error::PasswordsDiffer);
        }
        Ok(password)
    }
}

/// Reads a secret key, and asks for its password only when it was saved with one.
pub fn read_key<T>(
    path: &Path,
    source: &PasswordSource,
    parse: impl Fn(&str, Option<&Password>) -> arke::Result<T>,
) -> Result<T> {
    let text = read_text(path)?;
    match parse(text.expose_secret(), None) {
        Err(arke::Error::PasswordNeeded) => {
            let password = source.existing(&format!("Password of {}: ", path.display()))?;
            Ok(parse(text.expose_secret(), Some(&password))?)
        }
        parsed => Ok(parsed?),
    }
}

/// Writes a new file that only the current user can read, complete or not at all.
pub fn write_new(path: &Path, text: &str) -> Result<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut file = Builder::new()
        .tempfile_in(parent)
        .map_err(Error::at(path))?;
    file.write_all(text.as_bytes())
        .and_then(|()| file.as_file().sync_all())
        .map_err(Error::at(path))?;
    file.persist_noclobber(path)
        .map_err(|error| Error::at(path)(error.error))?;
    Ok(())
}

fn read(path: &Path) -> Result<Password> {
    let text = read_text(path)?;
    let line = text.expose_secret().lines().next().unwrap_or_default();
    Ok(Password::new(line))
}

fn read_text(path: &Path) -> Result<SecretString> {
    fs::read_to_string(path)
        .map(SecretString::from)
        .map_err(Error::at(path))
}

fn ask(question: &str) -> Result<Password> {
    let answer = rpassword::prompt_password(question).map_err(Error::Prompt)?;
    Ok(Password::new(SecretString::from(answer).expose_secret()))
}
