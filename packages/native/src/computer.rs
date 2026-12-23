//! Files and folders on a computer, chosen in the dialogs of the desktop.

use std::env;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

use arke::{Protection, Secret};
use arke_files::{Error, LocalFolder, Opened, Size, measure, open_path, protect_path, write_path};
use tauri::plugin::PluginApi;
use tauri::{AppHandle, Wry};
use tauri_plugin_dialog::{DialogExt, FilePath};

use crate::commands::Made;
use crate::failure::{Failure, Result};

/// More files of one name than anybody has. The search for a free name ends there.
const NAMES: u32 = 10_000;

pub struct Storage(AppHandle);

impl Storage {
    pub fn new(app: &AppHandle, _: PluginApi<Wry, ()>) -> tauri::Result<Self> {
        Ok(Self(app.clone()))
    }

    pub fn choose_file(&self) -> Result<Option<Document>> {
        let chosen = self.0.dialog().file().set_title("Choose A File");
        to_path(chosen.blocking_pick_file()).map(|path| path.map(Document::file))
    }

    pub fn choose_folder(&self) -> Result<Option<Document>> {
        let chosen = self.0.dialog().file().set_title("Choose A Folder");
        to_path(chosen.blocking_pick_folder()).map(|path| path.map(Document::folder))
    }

    pub fn choose_place(&self) -> Result<Option<Place>> {
        let chosen = self.0.dialog().file().set_title("Choose Where To Save");
        to_path(chosen.blocking_pick_folder()).map(|path| path.map(Place))
    }
}

fn to_path(chosen: Option<FilePath>) -> Result<Option<PathBuf>> {
    chosen
        .map(FilePath::into_path)
        .transpose()
        .map_err(|_| Failure {
            code: "UNREADABLE",
            message: "This is not on this computer. Copy it here first.".to_owned(),
        })
}

#[derive(Clone)]
pub struct Document {
    path: PathBuf,
    is_folder: bool,
}

impl Document {
    fn file(path: PathBuf) -> Self {
        Self {
            path,
            is_folder: false,
        }
    }

    fn folder(path: PathBuf) -> Self {
        Self {
            path,
            is_folder: true,
        }
    }

    pub fn name(&self) -> String {
        // The root folder has no name.
        self.path
            .file_name()
            .map_or_else(|| "folder".to_owned(), |name| name.display().to_string())
    }

    pub fn is_folder(&self) -> bool {
        self.is_folder
    }

    pub fn place(&self) -> Option<Place> {
        self.path.parent().map(|parent| Place(parent.to_owned()))
    }

    pub fn measure(&self) -> Result<Size> {
        if self.is_folder {
            return Ok(measure(&LocalFolder::new(&self.path))?);
        }
        let metadata = fs::metadata(&self.path).map_err(Error::at(&self.path))?;
        Ok(Size {
            files: 1,
            bytes: metadata.len(),
        })
    }

    pub fn open(&self) -> Result<File> {
        Ok(File::open(&self.path).map_err(Error::at(&self.path))?)
    }

    pub fn show(&self) -> Result<()> {
        tauri_plugin_opener::reveal_item_in_dir(&self.path).map_err(|_| Failure {
            code: "DEVICE",
            message: format!(
                "No file manager opened. It is here: {}",
                self.path.display()
            ),
        })
    }
}

/// A folder that results go into.
#[derive(Clone)]
pub struct Place(PathBuf);

impl Place {
    pub fn name(&self) -> String {
        let home = env::home_dir().filter(|home| home != Path::new("/"));
        match home.and_then(|home| self.0.strip_prefix(home).ok().map(Path::to_owned)) {
            Some(rest) if rest.as_os_str().is_empty() => "~".to_owned(),
            Some(rest) => format!("~/{}", rest.display()),
            None => self.0.display().to_string(),
        }
    }

    pub fn lock(&self, document: &Document, name: &str, protection: &Protection) -> Result<Made> {
        let destination = self.free_path(name)?;
        let report = protect_path(&document.path, &destination, protection)?;
        let skipped = report.skipped.iter();
        Ok(Made {
            document: Document::file(destination),
            skipped: skipped.map(|path| path.display().to_string()).collect(),
        })
    }

    pub fn unlock(&self, document: &Document, name: &str, secret: &Secret) -> Result<Made> {
        let destination = self.free_path(name)?;
        let document = match open_path(&document.path, &destination, secret)? {
            Opened::File => Document::file(destination),
            Opened::Folder => Document::folder(destination),
        };
        Ok(Made {
            document,
            skipped: Vec::new(),
        })
    }

    pub fn write(&self, name: &str, text: &str) -> Result<Made> {
        let destination = self.free_path(name)?;
        write_path(&destination, text.as_bytes())?;
        Ok(Made {
            document: Document::file(destination),
            skipped: Vec::new(),
        })
    }

    /// `photo.jpg`, or `photo (2).jpg` when that is taken.
    fn free_path(&self, name: &str) -> Result<PathBuf> {
        let name = Path::new(name)
            .file_name()
            .map(PathBuf::from)
            .unwrap_or_else(|| "arke".into());
        let stem = name.file_stem().unwrap_or_default().display().to_string();
        let extension = name
            .extension()
            .map(|extension| format!(".{}", extension.display()))
            .unwrap_or_default();
        let taken = self.0.join(&name);
        (1..NAMES)
            .map(|number| match number {
                1 => taken.clone(),
                _ => self.0.join(format!("{stem} ({number}){extension}")),
            })
            .find(|path| fs::symlink_metadata(path).is_err())
            .ok_or_else(|| Error::AlreadyExists(taken.clone()).into())
    }
}

#[cfg(test)]
mod tests {
    use arke::KeyFile;

    use super::*;

    #[test]
    fn a_folder_is_locked_and_unlocked_next_to_the_original() {
        let folder = tempfile::tempdir().expect("folder");
        let trip = folder.path().join("trip.2026");
        fs::create_dir(&trip).expect("creates");
        fs::write(trip.join("plan.txt"), b"Meet at noon").expect("writes");
        let key_file = KeyFile::generate();
        let protection = Protection::Locks(vec![key_file.lock()]);
        let secret = key_file.into();

        let document = Document::folder(trip.clone());
        let size = document.measure().expect("measures");
        assert_eq!((size.files, size.bytes), (1, 12));
        let place = document.place().expect("place");
        let locked = place.lock(&document, "trip.2026.age", &protection);
        let locked = locked.expect("locks").document;
        assert_eq!(locked.name(), "trip.2026.age");

        for name in ["trip (2).2026", "trip (3).2026"] {
            let opened = place.unlock(&locked, "trip.2026", &secret).expect("opens");
            assert!(opened.document.is_folder());
            assert_eq!(opened.document.name(), name);
            let content = fs::read(folder.path().join(name).join("plan.txt"));
            assert_eq!(content.expect("reads"), b"Meet at noon");
        }
        assert_eq!(fs::read_dir(&trip).expect("reads").count(), 1);
    }

    #[test]
    fn a_text_stays_in_its_place_and_replaces_nothing() {
        let folder = tempfile::tempdir().expect("folder");
        let place = Place(folder.path().to_owned());
        for (name, saved) in [
            ("my.key", "my.key"),
            ("my.key", "my (2).key"),
            ("../../my.key", "my (3).key"),
            ("..", "arke"),
        ] {
            let made = place.write(name, "secret").expect("writes");
            assert_eq!(made.document.name(), saved);
            assert!(folder.path().join(saved).is_file());
        }
    }
}
