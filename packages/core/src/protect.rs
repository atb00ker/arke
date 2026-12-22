use std::io::{self, Read, Write};

use age::armor::{ArmoredWriter, Format};
use age::stream::StreamWriter;
use age::{EncryptError, Encryptor, scrypt};

use crate::error::{Error, Result};
use crate::key_file::Lock;
use crate::password::{Effort, Password};

/// Who can open the content afterwards.
#[derive(Clone, Debug)]
pub enum Protection {
    /// Everyone who knows the password.
    Password { password: Password, effort: Effort },
    /// Everyone who has the key file of one of these locks. Add the lock of a spare key file to
    /// recover when the first one is lost.
    Locks(Vec<Lock>),
}

impl From<Password> for Protection {
    fn from(password: Password) -> Self {
        Self::Password {
            password,
            effort: Effort::default(),
        }
    }
}

/// Protects everything `input` has and writes the result to `output`. On an error, throw away
/// what was written.
pub fn protect(mut input: impl Read, output: impl Write, protection: &Protection) -> Result<()> {
    let mut writer = protected_writer(output, protection)?;
    io::copy(&mut input, &mut writer).map_err(Error::Io)?;
    writer.finish()?;
    Ok(())
}

/// Protects text. The result is text too, for a message or an email.
pub fn protect_text(text: &str, protection: &Protection) -> Result<String> {
    let mut writer = wrap(Vec::new(), protection, Format::AsciiArmor)?;
    writer.write_all(text.as_bytes()).map_err(Error::Io)?;
    let bytes = writer.finish()?;
    String::from_utf8(bytes).map_err(|error| Error::Io(io::Error::other(error)))
}

/// A writer that protects what is written to it, for content made on the fly. Call
/// [`ProtectedWriter::finish`] at the end, or the result cannot be opened.
pub fn protected_writer<W: Write>(
    output: W,
    protection: &Protection,
) -> Result<ProtectedWriter<W>> {
    wrap(output, protection, Format::Binary)
}

pub struct ProtectedWriter<W: Write>(StreamWriter<ArmoredWriter<W>>);

impl<W: Write> ProtectedWriter<W> {
    /// Writes the end of the protected content and gives the output back.
    pub fn finish(self) -> Result<W> {
        self.0
            .finish()
            .and_then(ArmoredWriter::finish)
            .map_err(Error::Io)
    }
}

impl<W: Write> Write for ProtectedWriter<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

fn wrap<W: Write>(
    output: W,
    protection: &Protection,
    format: Format,
) -> Result<ProtectedWriter<W>> {
    let encryptor = match protection {
        Protection::Password { password, effort } => {
            password.require_strong()?;
            let mut recipient = scrypt::Recipient::new(password.secret());
            recipient.set_work_factor(effort.work_factor());
            Encryptor::with_recipients(std::iter::once(&recipient as &dyn age::Recipient))
        }
        Protection::Locks(locks) => {
            Encryptor::with_recipients(locks.iter().map(|lock| &lock.0 as &dyn age::Recipient))
        }
    }
    .map_err(|error| match error {
        EncryptError::MissingRecipients => Error::LockNeeded,
        EncryptError::Io(error) => Error::Io(error),
        other => Error::Io(io::Error::other(other)),
    })?;

    ArmoredWriter::wrap_output(output, format)
        .and_then(|output| encryptor.wrap_output(output))
        .map(ProtectedWriter)
        .map_err(Error::Io)
}
