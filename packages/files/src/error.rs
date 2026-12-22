use std::io;
use std::path::{Path, PathBuf};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    #[error(transparent)]
    Arke(#[from] arke::Error),
    #[error("{} already exists. Choose another name.", .0.display())]
    AlreadyExists(PathBuf),
    #[error("{} is inside the folder to protect. Choose a place outside of it.", .0.display())]
    InsideSource(PathBuf),
    #[error("{} changed while it was being protected. Close the programs that use it and try again.", .0.display())]
    ChangedMeanwhile(PathBuf),
    #[error("The protected folder has an entry that could harm this computer: {0:?}")]
    UnsafeEntry(PathBuf),
    /// The path may come from a protected folder, so it is printed without control characters.
    #[error("{path:?}: {error}")]
    Path { path: PathBuf, error: io::Error },
}

impl Error {
    pub(crate) fn at(path: &Path) -> impl FnOnce(io::Error) -> Self {
        move |error| Self::Path {
            path: path.to_owned(),
            error,
        }
    }
}

/// Failures of the protected content itself, which `arke` explains.
impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Arke(error.into())
    }
}
