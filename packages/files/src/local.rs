//! Folders and files that have a path.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use tempfile::{Builder, NamedTempFile, TempDir};

use crate::error::{Error, Result};
use crate::places::{Details, Item, Kind, Source, Target};

const TEMPORARY_PREFIX: &str = ".arke-";

/// A folder on this computer.
#[derive(Clone, Debug)]
pub struct LocalFolder(PathBuf);

impl LocalFolder {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self(path.into())
    }
}

impl Source for LocalFolder {
    fn list(&self, folder: &Path) -> Result<Vec<Item>> {
        let folder = self.0.join(folder);
        fs::read_dir(&folder)
            .map_err(Error::at(&folder))?
            .map(|entry| {
                let entry = entry.map_err(Error::at(&folder))?;
                let path = entry.path();
                // Neither of these follows a link.
                let metadata = entry.metadata().map_err(Error::at(&path))?;
                let kind = if metadata.is_dir() {
                    Kind::Folder {
                        modified: metadata.modified().ok(),
                    }
                } else if metadata.is_file() {
                    Kind::File {
                        size: metadata.len(),
                    }
                } else {
                    Kind::Other
                };
                Ok(Item {
                    name: entry.file_name(),
                    kind,
                })
            })
            .collect()
    }

    fn open(&self, file: &Path) -> Result<File> {
        let path = self.0.join(file);
        File::open(&path).map_err(Error::at(&path))
    }
}

/// Collects under a hidden name and disappears unless it is persisted.
pub(crate) struct LocalTarget<'a> {
    parent: &'a Path,
    content: Content,
}

enum Content {
    Nothing,
    File(NamedTempFile),
    Folder(TempDir),
}

impl<'a> LocalTarget<'a> {
    pub(crate) fn new(parent: &'a Path) -> Self {
        Self {
            parent,
            content: Content::Nothing,
        }
    }

    pub(crate) fn persist(self, destination: &Path) -> Result<()> {
        match self.content {
            Content::Nothing => Ok(()),
            Content::File(file) => persist(file, destination),
            Content::Folder(folder) => {
                let path = folder.keep();
                fs::rename(&path, destination).map_err(|error| {
                    // The content must not stay behind under a hidden name.
                    let _ = fs::remove_dir_all(&path);
                    Error::at(destination)(error)
                })
            }
        }
    }

    fn path(&self, name: &Path) -> PathBuf {
        match &self.content {
            Content::Folder(folder) => folder.path().join(name),
            _ => self.parent.join(name),
        }
    }
}

impl Target for LocalTarget<'_> {
    fn start_file(&mut self) -> Result<File> {
        let file = temporary_file(self.parent)?;
        let output = file.as_file().try_clone()?;
        self.content = Content::File(file);
        Ok(output)
    }

    fn start_folder(&mut self) -> Result<()> {
        self.content = Content::Folder(temporary_folder(self.parent)?);
        Ok(())
    }

    fn add_folder(&mut self, name: &Path) -> Result<()> {
        fs::create_dir_all(self.path(name)).map_err(Error::at(name))
    }

    fn add_file(&mut self, name: &Path) -> Result<File> {
        let path = self.path(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(Error::at(name))?;
        }
        File::create_new(path).map_err(Error::at(name))
    }

    fn finish_file(&mut self, file: File, name: &Path, details: Details) -> Result<()> {
        file.set_modified(details.modified)
            .map_err(Error::at(name))?;
        #[cfg(unix)]
        if details.is_program {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(fs::Permissions::from_mode(0o700))
                .map_err(Error::at(name))?;
        }
        file.sync_all().map_err(Error::at(name))
    }
}

pub(crate) fn temporary_file(parent: &Path) -> Result<NamedTempFile> {
    Builder::new()
        .prefix(TEMPORARY_PREFIX)
        .tempfile_in(parent)
        .map_err(Error::at(parent))
}

/// A folder that nobody else on this computer can look into.
fn temporary_folder(parent: &Path) -> Result<TempDir> {
    let mut builder = Builder::new();
    builder.prefix(TEMPORARY_PREFIX);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o700));
    }
    builder.tempdir_in(parent).map_err(Error::at(parent))
}

/// Gives a finished file its name. It is on the disk by then, because people delete the original
/// next.
pub(crate) fn persist(file: NamedTempFile, destination: &Path) -> Result<()> {
    file.as_file().sync_all().map_err(Error::at(destination))?;
    file.persist_noclobber(destination)
        .map_err(|error| match error.error.kind() {
            io::ErrorKind::AlreadyExists => Error::AlreadyExists(destination.to_owned()),
            _ => Error::at(destination)(error.error),
        })?;
    Ok(())
}
