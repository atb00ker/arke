use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use arke::{KeyFile, Password, Protection, Secret, protected_writer};
use tar::{Builder, EntryType, Header};

use tempfile::TempDir;

use super::*;

struct Case {
    folder: TempDir,
    protection: Protection,
    secret: Secret,
}

impl Case {
    fn new() -> Self {
        let key_file = KeyFile::generate();
        Self {
            folder: tempfile::tempdir().expect("folder"),
            protection: Protection::Locks(vec![key_file.lock()]),
            secret: key_file.into(),
        }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    /// Writes a protected folder with one entry of the given kind, as a stranger could.
    fn hostile(&self, name: &str, kind: EntryType, modified: u64) -> PathBuf {
        let path = self.path("hostile.age");
        let file = fs::File::create(&path).expect("creates");
        let mut writer = protected_writer(file, &self.protection).expect("protects");
        std::io::Write::write_all(&mut writer, &folder::marker()).expect("writes");
        let mut header = Header::new_gnu();
        header.as_old_mut().name[..name.len()].copy_from_slice(name.as_bytes());
        header.set_entry_type(kind);
        header.set_link_name("/etc").expect("link");
        header.set_size(0);
        header.set_mode(0o777);
        header.set_mtime(modified);
        header.set_cksum();
        let mut builder = Builder::new(writer);
        builder.append(&header, std::io::empty()).expect("appends");
        builder
            .into_inner()
            .expect("builds")
            .finish()
            .expect("finishes");
        path
    }

    /// Everything directly inside the test folder, to see that failures leave nothing behind.
    fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(self.folder.path())
            .expect("reads")
            .map(|entry| entry.expect("entry").file_name().display().to_string())
            .collect();
        names.sort();
        names
    }
}

fn write(path: &Path, content: &[u8]) {
    fs::create_dir_all(path.parent().expect("parent")).expect("creates");
    fs::write(path, content).expect("writes");
}

#[test]
fn a_folder_comes_back_as_it_was() {
    let case = Case::new();
    let source = case.path("photos");
    let long = format!("{}/{}.txt", "deep/".repeat(30), "name".repeat(40));
    write(&source.join("summer/beach.jpg"), &[7; 200_000]);
    write(&source.join("notes é 🗝.txt"), b"hello");
    write(&source.join(&long), b"long");
    write(&source.join("empty.txt"), b"");
    fs::create_dir(source.join("nothing here")).expect("creates");
    let modified = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    fs::File::options()
        .write(true)
        .open(source.join("empty.txt"))
        .and_then(|file| file.set_modified(modified))
        .expect("sets the time");

    // The name says nothing about the content, and Arke finds out by itself.
    let protected = case.path("whatever.bin");
    let report = protect_path(&source, &protected, &case.protection).expect("protects");
    assert_eq!(report.files, 4);
    assert_eq!(report.skipped, Vec::<PathBuf>::new());
    let size = measure(&LocalFolder::new(&source)).expect("measures");
    assert_eq!((size.files, size.bytes), (4, 200_009));
    let bytes = fs::read(&protected).expect("reads");
    assert!(!bytes.windows(5).any(|part| part == b"beach"));

    let opened = case.path("opened");
    assert_eq!(
        open_path(&protected, &opened, &case.secret).expect("opens"),
        Opened::Folder
    );
    assert_eq!(
        fs::read(opened.join("summer/beach.jpg")).expect("reads"),
        [7; 200_000]
    );
    assert_eq!(
        fs::read(opened.join("notes é 🗝.txt")).expect("reads"),
        b"hello"
    );
    assert_eq!(fs::read(opened.join(&long)).expect("reads"), b"long");
    let empty = fs::metadata(opened.join("empty.txt")).expect("reads");
    assert_eq!(empty.len(), 0);
    assert_eq!(empty.modified().expect("time"), modified);
    assert!(opened.join("nothing here").is_dir());
    assert_eq!(case.names(), ["opened", "photos", "whatever.bin"]);
}

#[test]
fn a_file_comes_back_as_it_was() {
    let case = Case::new();
    for content in [&b""[..], b"short", &[9; 100_000]] {
        let source = case.path("file.bin");
        write(&source, content);
        protect_path(&source, &case.path("file.age"), &case.protection).expect("protects");
        let opened = open_path(&case.path("file.age"), &case.path("back.bin"), &case.secret);
        assert_eq!(opened.expect("opens"), Opened::File);
        assert_eq!(fs::read(case.path("back.bin")).expect("reads"), content);
        assert_eq!(fs::read(&source).expect("reads"), content);
        for name in ["file.age", "back.bin"] {
            fs::remove_file(case.path(name)).expect("removes");
        }
    }
}

#[test]
fn a_tar_file_stays_a_file() {
    let case = Case::new();
    let source = case.path("backup.tar");
    let mut builder = Builder::new(fs::File::create(&source).expect("creates"));
    let mut header = Header::new_gnu();
    header.set_size(5);
    builder
        .append_data(&mut header, "a.txt", &b"hello"[..])
        .expect("adds");
    builder.finish().expect("finishes");
    protect_path(&source, &case.path("backup.age"), &case.protection).expect("protects");
    let opened = open_path(
        &case.path("backup.age"),
        &case.path("back.tar"),
        &case.secret,
    );
    assert_eq!(opened.expect("opens"), Opened::File);
}

#[test]
fn nothing_is_overwritten() {
    let case = Case::new();
    let (source, taken) = (case.path("a.txt"), case.path("taken"));
    write(&source, b"a");
    write(&taken, b"precious");
    let result = protect_path(&source, &taken, &case.protection);
    assert!(matches!(result, Err(Error::AlreadyExists(_))));
    protect_path(&source, &case.path("a.age"), &case.protection).expect("protects");
    let result = open_path(&case.path("a.age"), &taken, &case.secret);
    assert!(matches!(result, Err(Error::AlreadyExists(_))));
    assert_eq!(fs::read(&taken).expect("reads"), b"precious");
}

#[test]
fn a_folder_is_not_protected_into_itself() {
    let case = Case::new();
    let source = case.path("docs");
    write(&source.join("sub/a.txt"), b"a");
    let result = protect_path(&source, &source.join("sub/docs.age"), &case.protection);
    assert!(matches!(result, Err(Error::InsideSource(_))));
}

#[test]
fn failures_leave_nothing_behind() {
    let case = Case::new();
    write(&case.path("docs/a.txt"), &[1; 200_000]);
    let weak = Protection::from(Password::new("password"));
    let result = protect_path(&case.path("docs"), &case.path("docs.age"), &weak);
    assert!(matches!(
        result,
        Err(Error::Arke(arke::Error::WeakPassword))
    ));

    protect_path(&case.path("docs"), &case.path("docs.age"), &case.protection).expect("protects");
    let wrong = Secret::from(KeyFile::generate());
    let result = open_path(&case.path("docs.age"), &case.path("back"), &wrong);
    assert!(matches!(
        result,
        Err(Error::Arke(arke::Error::WrongKeyFile))
    ));

    let whole = fs::read(case.path("docs.age")).expect("reads");
    for length in [whole.len() - 1, whole.len() - 1000, 100_000] {
        fs::write(case.path("docs.age"), &whole[..length]).expect("writes");
        let result = open_path(&case.path("docs.age"), &case.path("back"), &case.secret);
        assert!(
            matches!(result, Err(Error::Arke(arke::Error::Damaged))),
            "{length}: {result:?}"
        );
    }
    assert_eq!(case.names(), ["docs", "docs.age"]);
}

#[test]
fn entries_of_a_stranger_stay_inside() {
    let case = Case::new();
    for (name, kind) in [
        ("../outside", EntryType::Regular),
        ("/tmp/arke-outside", EntryType::Regular),
        ("inner/../../outside", EntryType::Directory),
        ("link", EntryType::Symlink),
        ("link", EntryType::Link),
        ("sparse", EntryType::GNUSparse),
        ("pipe", EntryType::Fifo),
    ] {
        let hostile = case.hostile(name, kind, 0);
        let result = open_path(&hostile, &case.path("back"), &case.secret);
        assert!(result.is_err(), "{name}");
        assert_eq!(case.names(), ["hostile.age"], "{name}");
    }
    assert!(!Path::new("/tmp/arke-outside").exists());
}

#[test]
fn an_impossible_time_of_a_stranger_is_damage() {
    let case = Case::new();
    let hostile = case.hostile("file", EntryType::Regular, u64::MAX);
    let result = open_path(&hostile, &case.path("back"), &case.secret);
    assert!(result.is_err());
    assert_eq!(case.names(), ["hostile.age"]);
}

#[cfg(unix)]
#[test]
fn links_are_reported_and_programs_stay_programs() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let case = Case::new();
    let source = case.path("tools");
    write(&source.join("run.sh"), b"#!/bin/sh");
    write(&case.path("secret.txt"), b"not part of the folder");
    fs::set_permissions(source.join("run.sh"), fs::Permissions::from_mode(0o755)).expect("sets");
    symlink(case.path("secret.txt"), source.join("link")).expect("links");

    let report =
        protect_path(&source, &case.path("tools.age"), &case.protection).expect("protects");
    assert_eq!(report.files, 1);
    assert_eq!(report.skipped, [source.join("link")]);
    open_path(&case.path("tools.age"), &case.path("back"), &case.secret).expect("opens");
    let mode = |path: &str| {
        let metadata = fs::metadata(case.path(path)).expect("reads");
        metadata.permissions().mode() & 0o777
    };
    assert_eq!(mode("back/run.sh"), 0o700);
    assert_eq!(mode("back"), 0o700);
    assert_eq!(mode("tools.age"), 0o600);
}
