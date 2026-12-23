//! Folders as tar archives. Only plain files and folders go in and come out.

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tar::{Archive, Builder, Entry, EntryType, Header, HeaderMode};

use crate::Report;
use crate::error::{Error, Result};
use crate::places::{Details, Kind, Source, Target};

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

pub(crate) fn pack(source: &dyn Source, mut writer: impl Write) -> Result<Report> {
    writer.write_all(&marker()).map_err(arke::Error::Io)?;
    let mut builder = Builder::new(writer);
    let mut report = Report::default();
    let mut folders = vec![PathBuf::new()];
    while let Some(folder) = folders.pop() {
        for item in source.list(&folder)? {
            let name = folder.join(item.name);
            match item.kind {
                Kind::Folder { modified } => {
                    append_folder(&mut builder, &name, modified)?;
                    folders.push(name);
                }
                Kind::File { .. } => {
                    append_file(&mut builder, source.open(&name)?, &name)?;
                    report.files += 1;
                }
                Kind::Other => report.skipped.push(name),
            }
        }
    }
    builder.finish().map_err(arke::Error::Io)?;
    Ok(report)
}

fn append_folder(
    builder: &mut Builder<impl Write>,
    name: &Path,
    modified: Option<SystemTime>,
) -> Result<()> {
    let mut header = Header::new_gnu();
    header.set_entry_type(EntryType::Directory);
    header.set_mode(0o755);
    header.set_size(0);
    set_modified(&mut header, modified);
    builder
        .append_data(&mut header, name, io::empty())
        .map_err(Error::at(name))
}

/// Keeps the time of the last change and whether the file is a program. The owner's name and ids
/// stay out.
fn append_file(builder: &mut Builder<impl Write>, file: File, name: &Path) -> Result<()> {
    let metadata = file.metadata().map_err(Error::at(name))?;
    // Some apps hand out files as a stream without a length, which would be protected as empty.
    if !metadata.is_file() {
        return Err(Error::NotOnDevice(name.to_owned()));
    }
    let mut header = Header::new_gnu();
    header.set_metadata_in_mode(&metadata, HeaderMode::Deterministic);
    set_modified(&mut header, metadata.modified().ok());
    let mut content = Counted {
        count: 0,
        reader: file.take(metadata.len()),
    };
    builder
        .append_data(&mut header, name, &mut content)
        .map_err(Error::at(name))?;
    // The archive already says how long the file is, so a file that shrank would break it.
    if content.count == metadata.len() {
        Ok(())
    } else {
        Err(Error::ChangedMeanwhile(name.to_owned()))
    }
}

fn set_modified(header: &mut Header, modified: Option<SystemTime>) {
    let modified = modified.and_then(|time| time.duration_since(UNIX_EPOCH).ok());
    header.set_mtime(modified.map_or(0, |time| time.as_secs()));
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
pub(crate) fn unpack(reader: impl Read, target: &mut dyn Target) -> Result<()> {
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
        match entry.header().entry_type() {
            EntryType::Directory => target.add_folder(&name)?,
            EntryType::Regular => unpack_file(&mut entry, target, &name)?,
            _ => return Err(Error::UnsafeEntry(name)),
        }
    }
    // Damage and missing parts show only once everything was read.
    io::copy(&mut archive.into_inner(), &mut io::sink())?;
    Ok(())
}

fn unpack_file(entry: &mut Entry<impl Read>, target: &mut dyn Target, name: &Path) -> Result<()> {
    let mut file = target.add_file(name)?;
    io::copy(entry, &mut file)?;
    // Whoever made the archive chose the time, and not every number is one.
    let modified = UNIX_EPOCH
        .checked_add(Duration::from_secs(entry.header().mtime()?))
        .ok_or(arke::Error::Damaged)?;
    let details = Details {
        modified,
        is_program: entry.header().mode()? & 0o100 != 0,
    };
    target.finish_file(file, name, details)
}
