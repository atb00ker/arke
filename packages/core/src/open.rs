use std::io::{self, BufReader, Chain, Cursor, Read, Write};

use age::armor::ArmoredReader;
use age::stream::StreamReader;
use age::{DecryptError, Decryptor, Identity, scrypt};

use crate::error::{Error, Result};
use crate::key_file::KeyFile;
use crate::password::{Effort, Password};

const BINARY_START: &[u8] = b"age-encryption.org/";
const TEXT_START: &str = "-----BEGIN AGE ENCRYPTED FILE-----";
const TEXT_END: &str = "-----END AGE ENCRYPTED FILE-----";

/// What opens protected content.
#[derive(Debug)]
pub enum Secret {
    Password {
        password: Password,
        /// Content that asks for more work than this is refused, because whoever made it chooses
        /// how much memory opening it takes.
        limit: Effort,
    },
    KeyFile(KeyFile),
}

impl From<Password> for Secret {
    fn from(password: Password) -> Self {
        Self::Password {
            password,
            limit: Effort::Stronger,
        }
    }
}

impl From<KeyFile> for Secret {
    fn from(key_file: KeyFile) -> Self {
        Self::KeyFile(key_file)
    }
}

/// What to ask a person for before opening.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Needed {
    Password,
    KeyFile,
}

/// Tells whether protected content needs a password or a key file. Reads only its beginning.
pub fn needed(input: impl Read) -> Result<Needed> {
    decryptor(input).map(|decryptor| needs(&decryptor))
}

/// [`needed`] for protected text, with or without other words around it.
pub fn needed_text(text: &str) -> Result<Needed> {
    needed(extract(text)?.as_bytes())
}

/// Opens everything `input` has and writes the content to `output`. Damage at the end is only
/// found at the end: on an error, throw away what was written.
pub fn open(input: impl Read, mut output: impl Write, secret: &Secret) -> Result<()> {
    io::copy(&mut open_reader(input, secret)?, &mut output)?;
    Ok(())
}

/// Opens protected text. Words around it, such as the rest of an email, are ignored.
pub fn open_text(text: &str, secret: &Secret) -> Result<String> {
    let mut content = Vec::new();
    open(extract(text)?.as_bytes(), &mut content, secret)?;
    String::from_utf8(content).map_err(|_| Error::NotText)
}

/// A reader of the content, for content that is used while it is opened. Until it was read to its
/// end without an error, the content may be incomplete.
pub fn open_reader<R: Read>(input: R, secret: &Secret) -> Result<OpenedReader<R>> {
    let decryptor = decryptor(input)?;
    let opened = match (secret, needs(&decryptor)) {
        (Secret::Password { password, limit }, Needed::Password) => {
            let mut identity = scrypt::Identity::new(password.secret());
            identity.set_max_work_factor(limit.work_factor());
            decryptor.decrypt(std::iter::once(&identity as &dyn Identity))
        }
        (Secret::KeyFile(key_file), Needed::KeyFile) => {
            decryptor.decrypt(std::iter::once(&key_file.0 as &dyn Identity))
        }
        (_, Needed::Password) => return Err(Error::PasswordNeeded),
        (_, Needed::KeyFile) => return Err(Error::KeyFileNeeded),
    };
    opened.map(OpenedReader).map_err(|error| match error {
        DecryptError::DecryptionFailed => Error::WrongPassword,
        DecryptError::NoMatchingKeys => Error::WrongKeyFile,
        DecryptError::ExcessiveWork { .. } => Error::TooDemanding,
        DecryptError::Io(error) => error.into(),
        _ => Error::Damaged,
    })
}

type Input<R> = ArmoredReader<BufReader<Chain<Cursor<Vec<u8>>, R>>>;

pub struct OpenedReader<R: Read>(StreamReader<Input<R>>);

impl<R: Read> Read for OpenedReader<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.0.read(buffer)
    }
}

fn decryptor<R: Read>(mut input: R) -> Result<Decryptor<Input<R>>> {
    let mut start = Vec::new();
    input
        .by_ref()
        .take(TEXT_START.len() as u64)
        .read_to_end(&mut start)?;
    if !start.starts_with(BINARY_START) && start != TEXT_START.as_bytes() {
        return Err(Error::NotProtected);
    }
    let input = ArmoredReader::new(Cursor::new(start).chain(input));
    Decryptor::new_buffered(input).map_err(|error| match error {
        DecryptError::Io(error) => error.into(),
        _ => Error::Damaged,
    })
}

fn needs<R: Read>(decryptor: &Decryptor<R>) -> Needed {
    if decryptor.is_scrypt() {
        Needed::Password
    } else {
        Needed::KeyFile
    }
}

/// Finds protected text and undoes what mail programs do to it: indentation and other line ends.
fn extract(text: &str) -> Result<String> {
    let (_, rest) = text.split_once(TEXT_START).ok_or(Error::NotProtected)?;
    let (body, _) = rest.split_once(TEXT_END).ok_or(Error::Damaged)?;
    let lines: Vec<&str> = body
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    Ok(format!("{TEXT_START}\n{}\n{TEXT_END}\n", lines.join("\n")))
}
