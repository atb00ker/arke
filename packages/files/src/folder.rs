//! Folders as tar archives. Only plain files and folders go in and come out.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use tar::{Archive, Builder, Entry, EntryType, Header, HeaderMode};

use crate::Report;
use crate::error::{Error, Result};

const BLOCK: usize = 512;

/// The start of every protected folder: a tar comment, which other tar programs skip. It tells a
/// folder from a file whatever the protected file is called, also from a file that is a tar
/// archive itself.
pub(crate) fn marker() -> Vec<u8> {
    let comment = b"23 comment=arke folder\n";
    let mut header = Header::new_ustar();
    header.set_entry_type(EntryType::XGlobalHeader);
    header.set_size(comment.len() as u64);
    header.set_cksum();
    let mut marker = header.as_bytes().to_vec();
    marker.extend(comment);
    marker.resize(2 * BLOCK, 0);
    marker
}

pub(crate) fn pack(source: &Path, mut writer: impl Write) -> Result<Report> {
    writer.write_all(&marker()).map_err(arke::Error::Io)?;
    let mut builder = Builder::new(writer);
    let mut report = Report::default();
    let mut folders = vec![PathBuf::new()];
    while let Some(folder) = folders.pop() {
        let path = source.join(&folder);
        for entry in fs::read_dir(&path).map_err(Error::at(&path))? {
            let entry = entry.map_err(Error::at(&path))?;
            let name = folder.join(entry.file_name());
            let path = entry.path();
            let kind = entry.file_type().map_err(Error::at(&path))?;
            if kind.is_dir() {
                append_folder(&mut builder, &path, &name)?;
                folders.push(name);
            } else if kind.is_file() {
                append_file(&mut builder, &path, &name)?;
                report.files += 1;
            } else {
                report.skipped.push(path);
            }
        }
    }
    builder.finish().map_err(arke::Error::Io)?;
    Ok(report)
}

fn append_folder(builder: &mut Builder<impl Write>, path: &Path, name: &Path) -> Result<()> {
    let metadata = fs::metadata(path).map_err(Error::at(path))?;
    builder
        .append_data(&mut header(&metadata), name, io::empty())
        .map_err(Error::at(path))
}

fn append_file(builder: &mut Builder<impl Write>, path: &Path, name: &Path) -> Result<()> {
    let file = File::open(path).map_err(Error::at(path))?;
    let metadata = file.metadata().map_err(Error::at(path))?;
    let mut content = Counted {
        count: 0,
        reader: file.take(metadata.len()),
    };
    builder
        .append_data(&mut header(&metadata), name, &mut content)
        .map_err(Error::at(path))?;
    // The archive already says how long the file is, so a file that shrank would break it.
    if content.count == metadata.len() {
        Ok(())
    } else {
        Err(Error::ChangedMeanwhile(path.to_owned()))
    }
}

/// Keeps the time of the last change and whether a file is a program. The owner's name and ids
/// stay out.
fn header(metadata: &fs::Metadata) -> Header {
    let mut header = Header::new_gnu();
    header.set_metadata_in_mode(metadata, HeaderMode::Deterministic);
    let modified = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok());
    header.set_mtime(modified.map_or(0, |time| time.as_secs()));
    header
}

struct Counted<R> {
    count: u64,
    reader: R,
}

impl<R: Read> Read for Counted<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let count = self.reader.read(buffer)?;
        self.count += count as u64;
        Ok(count)
    }
}

/// Unpacks into an empty folder. The archive may come from a stranger, because anyone can protect
/// a folder with a lock: an entry can only become a new file or folder inside `target`.
pub(crate) fn unpack(reader: impl Read, target: &Path) -> Result<()> {
    let mut archive = Archive::new(reader);
    for entry in archive.entries()? {
        let mut entry = entry?;
        let name = entry.path()?.into_owned();
        let is_inside = name
            .components()
            .all(|part| matches!(part, Component::Normal(_)));
        if !is_inside {
            return Err(Error::UnsafeEntry(name));
        }
        let path = target.join(&name);
        match entry.header().entry_type() {
            EntryType::Directory => fs::create_dir_all(&path).map_err(Error::at(&name))?,
            EntryType::Regular => unpack_file(&mut entry, &path, &name)?,
            _ => return Err(Error::UnsafeEntry(name)),
        }
    }
    // Damage and missing parts show only once everything was read.
    io::copy(&mut archive.into_inner(), &mut io::sink())?;
    Ok(())
}

fn unpack_file(entry: &mut Entry<impl Read>, path: &Path, name: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(Error::at(name))?;
    }
    let mut file = File::create_new(path).map_err(Error::at(name))?;
    io::copy(entry, &mut file)?;
    let modified = UNIX_EPOCH + Duration::from_secs(entry.header().mtime()?);
    file.set_modified(modified).map_err(Error::at(name))?;
    #[cfg(unix)]
    if entry.header().mode()? & 0o100 != 0 {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o700))
            .map_err(Error::at(name))?;
    }
    file.sync_all().map_err(Error::at(name))
}
