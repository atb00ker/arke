use std::ffi::OsString;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::error::Result;

/// A folder to protect, wherever it is. Every path is relative to it, and the folder itself is
/// the empty path.
pub trait Source {
    /// What is directly inside a folder.
    fn list(&self, folder: &Path) -> Result<Vec<Item>>;

    /// A real file, whose length is known.
    fn open(&self, file: &Path) -> Result<File>;
}

#[derive(Clone, Debug)]
pub struct Item {
    pub name: OsString,
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug)]
pub enum Kind {
    Folder {
        modified: Option<SystemTime>,
    },
    File {
        size: u64,
    },
    /// Links and special files, which are left out.
    Other,
}

/// The new place that an opened file or folder goes to. It gets either one file or one folder.
/// Names are relative to that folder and stay inside it.
pub trait Target {
    fn start_file(&mut self) -> Result<File>;

    fn start_folder(&mut self) -> Result<()>;

    /// Adds a folder, with the ones around it. It may be there already.
    fn add_folder(&mut self, name: &Path) -> Result<()>;

    /// Adds an empty file, with the folders around it. It is never there already.
    fn add_file(&mut self, name: &Path) -> Result<File>;

    /// Called once the content of an added file was written.
    fn finish_file(&mut self, file: File, name: &Path, details: Details) -> Result<()>;
}

/// What a file was like when it was protected.
#[derive(Clone, Copy, Debug)]
pub struct Details {
    pub modified: SystemTime,
    pub is_program: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Size {
    pub files: u64,
    pub bytes: u64,
}

/// Counts what is in a folder, to show it to the person before they protect it.
pub fn measure(source: &dyn Source) -> Result<Size> {
    let mut size = Size::default();
    let mut folders = vec![PathBuf::new()];
    while let Some(folder) = folders.pop() {
        for item in source.list(&folder)? {
            match item.kind {
                Kind::Folder { .. } => folders.push(folder.join(item.name)),
                Kind::File { size: bytes } => {
                    size.files += 1;
                    size.bytes += bytes;
                }
                Kind::Other => {}
            }
        }
    }
    Ok(size)
}
