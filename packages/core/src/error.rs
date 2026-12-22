use std::io;

pub type Result<T> = std::result::Result<T, Error>;

/// What went wrong, in words a person can act on. [`Error::code`] is stable for programs.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    #[error("This password is too easy to guess. Use more words, or let Arke make one for you.")]
    WeakPassword,
    #[error("This password does not open it. Check for typing mistakes and try again.")]
    WrongPassword,
    #[error("This key file does not open it. It was protected for a different key.")]
    WrongKeyFile,
    #[error("A password is needed to open this.")]
    PasswordNeeded,
    #[error("A key file is needed to open this.")]
    KeyFileNeeded,
    #[error("Choose at least one lock to protect this with.")]
    LockNeeded,
    #[error("This is not protected content.")]
    NotProtected,
    #[error("This was changed or is incomplete, so it cannot be opened. Ask for a new copy.")]
    Damaged,
    #[error("Opening this needs more memory than is allowed here. Try on another computer.")]
    TooDemanding,
    #[error("The content is a file, not text.")]
    NotText,
    #[error("This is not an Arke key file.")]
    NotKeyFile,
    #[error("This is not a lock. A lock starts with \"age1pq1\".")]
    NotLock,
    #[error("This is not a signing key.")]
    NotSigningKey,
    #[error("This is not a public signing key.")]
    NotVerifyingKey,
    #[error("This is not a signature.")]
    NotSignature,
    #[error("Someone else signed this: the signature does not belong to this public signing key.")]
    WrongSigner,
    #[error("The content or its signature was changed after signing. Do not trust it.")]
    Changed,
    #[error("A signature note must be one line of plain text, up to 1000 bytes.")]
    InvalidNote,
    #[error("Reading or writing failed: {0}")]
    Io(#[source] io::Error),
}

impl Error {
    /// A stable name of the error for programs.
    pub fn code(&self) -> &'static str {
        match self {
            Self::WeakPassword => "WEAK_PASSWORD",
            Self::WrongPassword => "WRONG_PASSWORD",
            Self::WrongKeyFile => "WRONG_KEY_FILE",
            Self::PasswordNeeded => "PASSWORD_NEEDED",
            Self::KeyFileNeeded => "KEY_FILE_NEEDED",
            Self::LockNeeded => "LOCK_NEEDED",
            Self::NotProtected => "NOT_PROTECTED",
            Self::Damaged => "DAMAGED",
            Self::TooDemanding => "TOO_DEMANDING",
            Self::NotText => "NOT_TEXT",
            Self::NotKeyFile => "NOT_KEY_FILE",
            Self::NotLock => "NOT_LOCK",
            Self::NotSigningKey => "NOT_SIGNING_KEY",
            Self::NotVerifyingKey => "NOT_VERIFYING_KEY",
            Self::NotSignature => "NOT_SIGNATURE",
            Self::WrongSigner => "WRONG_SIGNER",
            Self::Changed => "CHANGED",
            Self::InvalidNote => "INVALID_NOTE",
            Self::Io(_) => "IO",
        }
    }
}

/// Protected content reports damage through the reader it is read from, as these two kinds.
impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof => Self::Damaged,
            _ => Self::Io(error),
        }
    }
}
