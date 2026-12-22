use std::io;
use std::path::{Path, PathBuf};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Arke(#[from] arke::Error),
    #[error(transparent)]
    Files(#[from] arke_files::Error),
    #[error("{}: {error}", path.display())]
    Path { path: PathBuf, error: io::Error },
    #[error("The two passwords are not the same.")]
    PasswordsDiffer,
    #[error("Say where to put the content with --output, because the name does not end in .age.")]
    OutputNeeded,
    #[error("The password could not be read: {0}")]
    Prompt(io::Error),
    #[error("Reading or writing failed: {0}")]
    Terminal(#[from] io::Error),
}

impl Error {
    pub fn at(path: &Path) -> impl FnOnce(io::Error) -> Self {
        move |error| Self::Path {
            path: path.to_owned(),
            error,
        }
    }
}
