//! Protects and opens files and whole folders on this device, on top of `arke`.
//!
//! The original is only read, never changed or deleted. The result appears under its name once it
//! is complete, so a failure leaves nothing half done, and an existing file or folder is never
//! overwritten.
//!
//! A protected folder is a tar archive in the age format, so `age -d folder.age | tar x` opens it
//! without Arke. Names, sizes and the folder's structure are protected along with the content. The
//! size of the whole is not.
//!
//! [`protect_path`] and [`open_path`] are for programs that work with paths. Android gives an app
//! documents instead, and [`Source`] and [`Target`] are what its app implements for them.

mod error;
mod folder;
mod local;
mod places;

#[cfg(test)]
mod tests;

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use arke::{Protection, Secret, open_reader, protected_writer};

use crate::local::LocalTarget;

pub use crate::error::{Error, Result};
pub use crate::local::LocalFolder;
pub use crate::places::{Details, Item, Kind, Size, Source, Target, measure};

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
    let is_folder = fs::metadata(source).map_err(Error::at(source))?.is_dir();
    let parent = new_parent(destination)?;
    if is_folder && is_inside(parent, source)? {
        return Err(Error::InsideSource(destination.to_owned()));
    }

    let mut output = local::temporary_file(parent)?;
    let report = if is_folder {
        let mut report = protect_folder(&LocalFolder::new(source), &mut output, protection)?;
        for path in &mut report.skipped {
            *path = source.join(&*path);
        }
        report
    } else {
        let mut writer = protected_writer(&mut output, protection)?;
        let mut file = File::open(source).map_err(Error::at(source))?;
        io::copy(&mut file, &mut writer).map_err(Error::at(source))?;
        writer.finish()?;
        Report {
            files: 1,
            skipped: Vec::new(),
        }
    };
    local::persist(output, destination)?;
    Ok(report)
}

/// Protects a folder with everything in it. On an error, throw away what was written.
pub fn protect_folder(
    source: &dyn Source,
    output: impl Write,
    protection: &Protection,
) -> Result<Report> {
    let mut writer = protected_writer(output, protection)?;
    let report = folder::pack(source, &mut writer)?;
    writer.finish()?;
    Ok(report)
}

/// Writes the new file `destination`, which only the current user can read.
pub fn write_path(destination: &Path, content: &[u8]) -> Result<()> {
    let mut output = local::temporary_file(new_parent(destination)?)?;
    output.write_all(content).map_err(Error::at(destination))?;
    local::persist(output, destination)
}

/// Opens a protected file or folder into the new file or folder `destination`, which only the
/// current user can read.
pub fn open_path(source: &Path, destination: &Path, secret: &Secret) -> Result<Opened> {
    let mut target = LocalTarget::new(new_parent(destination)?);
    let opened = open_into(
        File::open(source).map_err(Error::at(source))?,
        &mut target,
        secret,
    )?;
    require_new(destination)?;
    target.persist(destination)?;
    Ok(opened)
}

/// Opens a protected file or folder. On an error, throw away what `target` got.
pub fn open_into(input: impl Read, target: &mut dyn Target, secret: &Secret) -> Result<Opened> {
    let mut reader = open_reader(input, secret)?;
    let marker = folder::marker();
    let mut start = Vec::new();
    reader
        .by_ref()
        .take(marker.len() as u64)
        .read_to_end(&mut start)?;

    if start == marker {
        target.start_folder()?;
        folder::unpack(reader, target)?;
        Ok(Opened::Folder)
    } else {
        let mut output = target.start_file()?;
        io::copy(&mut start.as_slice().chain(reader), &mut output)?;
        output.sync_all()?;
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
