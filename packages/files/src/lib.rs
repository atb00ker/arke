//! Protects and opens files and whole folders on this device, on top of `arke`.
//!
//! The original is only read, never changed or deleted. The result appears under its name once it
//! is complete, so a failure leaves nothing half done, and an existing file or folder is never
//! overwritten.
//!
//! A protected folder is a tar archive in the age format, so `age -d folder.age | tar x` opens it
//! without Arke. Names, sizes and the folder's structure are protected along with the content. The
//! size of the whole is not.

mod error;
mod folder;

#[cfg(test)]
mod tests;

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use arke::{Protection, Secret, open_reader, protected_writer};
use tempfile::{Builder, NamedTempFile, TempDir};

pub use crate::error::{Error, Result};

const TEMPORARY_PREFIX: &str = ".arke-";

/// What was protected.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Report {
    pub files: u64,
    /// Links and special files, such as sockets, which are left out. Tell the person about them
    /// before they delete the original.
    pub skipped: Vec<PathBuf>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Opened {
    File,
    Folder,
}

/// Protects a file or a folder with everything in it, into the new file `destination`.
pub fn protect_path(source: &Path, destination: &Path, protection: &Protection) -> Result<Report> {
    let metadata = fs::metadata(source).map_err(Error::at(source))?;
    let parent = new_parent(destination)?;
    if metadata.is_dir() && is_inside(parent, source)? {
        return Err(Error::InsideSource(destination.to_owned()));
    }

    let mut output = temporary_file(parent)?;
    let mut writer = protected_writer(output.as_file_mut(), protection)?;
    let report = if metadata.is_dir() {
        folder::pack(source, &mut writer)?
    } else {
        let mut file = File::open(source).map_err(Error::at(source))?;
        io::copy(&mut file, &mut writer).map_err(Error::at(source))?;
        Report {
            files: 1,
            skipped: Vec::new(),
        }
    };
    writer.finish()?;
    persist(output, destination)?;
    Ok(report)
}

/// Opens a protected file or folder into the new file or folder `destination`, which only the
/// current user can read.
pub fn open_path(source: &Path, destination: &Path, secret: &Secret) -> Result<Opened> {
    let parent = new_parent(destination)?;
    let mut reader = open_reader(File::open(source).map_err(Error::at(source))?, secret)?;
    let marker = folder::marker();
    let mut start = Vec::new();
    reader
        .by_ref()
        .take(marker.len() as u64)
        .read_to_end(&mut start)?;

    if start == marker {
        let temporary = temporary_folder(parent)?;
        folder::unpack(reader, temporary.path())?;
        require_new(destination)?;
        let path = temporary.keep();
        fs::rename(&path, destination).map_err(|error| {
            // The content must not stay behind under a hidden name.
            let _ = fs::remove_dir_all(&path);
            Error::at(destination)(error)
        })?;
        Ok(Opened::Folder)
    } else {
        let mut output = temporary_file(parent)?;
        io::copy(&mut start.as_slice().chain(reader), output.as_file_mut())?;
        persist(output, destination)?;
        Ok(Opened::File)
    }
}

/// The folder a new file goes into, when nothing has its name yet.
fn new_parent(destination: &Path) -> Result<&Path> {
    require_new(destination)?;
    Ok(match destination.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    })
}

fn require_new(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(_) => Err(Error::AlreadyExists(path.to_owned())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(Error::at(path)(error)),
    }
}

fn is_inside(path: &Path, folder: &Path) -> Result<bool> {
    let path = path.canonicalize().map_err(Error::at(path))?;
    let folder = folder.canonicalize().map_err(Error::at(folder))?;
    Ok(path.starts_with(folder))
}

fn temporary_file(parent: &Path) -> Result<NamedTempFile> {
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
fn persist(file: NamedTempFile, destination: &Path) -> Result<()> {
    file.as_file().sync_all().map_err(Error::at(destination))?;
    file.persist_noclobber(destination)
        .map_err(|error| match error.error.kind() {
            io::ErrorKind::AlreadyExists => Error::AlreadyExists(destination.to_owned()),
            _ => Error::at(destination)(error.error),
        })?;
    Ok(())
}
