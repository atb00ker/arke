//! Files and folders on an Android phone. A person picks each of them in the system's own picker,
//! and the app asks for no permission. `DevicePlugin.kt` of `apps/apk` does the talking.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Write};
use std::os::fd::{FromRawFd, RawFd};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, UNIX_EPOCH};

use arke::{Protection, Secret, protected_writer};
use arke_files::{
    Details, Error, Item, Kind, Opened, Size, Source, Target, measure, open_into, protect_folder,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tauri::plugin::{PluginApi, PluginHandle};
use tauri::{AppHandle, Wry};

use crate::commands::Made;
use crate::failure::{Failure, Result};

/// What a result is called until it is complete. File managers hide it.
const UNFINISHED: &str = ".arke-unfinished";

/// The Kotlin side.
#[derive(Clone)]
struct Phone(PluginHandle<Wry>);

impl Phone {
    fn ask<T: DeserializeOwned>(&self, command: &str, input: Value) -> io::Result<T> {
        self.0
            .run_mobile_plugin(command, input)
            .map_err(|error| io::Error::other(error.to_string()))
    }

    fn list(&self, folder: &str) -> io::Result<Vec<Listed>> {
        #[derive(Deserialize)]
        struct Answer {
            items: Vec<Listed>,
        }
        let answer: Answer = self.ask("list", json!({ "address": folder }))?;
        Ok(answer.items)
    }

    #[expect(unsafe_code, reason = "Android hands over an open file as a number")]
    fn open(&self, address: &str, write: bool) -> io::Result<File> {
        #[derive(Deserialize)]
        struct Answer {
            file: RawFd,
        }
        let answer: Answer = self.ask("open", json!({ "address": address, "write": write }))?;
        // SAFETY: Kotlin detached the file, so nothing else uses or closes it.
        Ok(unsafe { File::from_raw_fd(answer.file) })
    }

    fn create(&self, folder: &str, name: &str, is_folder: bool) -> io::Result<String> {
        let made: Named = self.ask(
            "create",
            json!({ "folder": folder, "name": name, "asFolder": is_folder }),
        )?;
        Ok(made.address)
    }
}

/// A file or folder, by the address Android gives it.
#[derive(Deserialize)]
struct Named {
    address: String,
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Listed {
    address: String,
    name: String,
    is_folder: bool,
    is_file: bool,
    size: u64,
    /// In milliseconds. Zero when it is unknown.
    modified: u64,
}

pub struct Storage(Phone);

impl Storage {
    pub fn new(_: &AppHandle, api: PluginApi<Wry, ()>) -> tauri::Result<Self> {
        let handle = api.register_android_plugin("io.github.atb00ker.arke", "DevicePlugin")?;
        Ok(Self(Phone(handle)))
    }

    pub fn choose_file(&self) -> Result<Option<Document>> {
        let picked = self.pick("pickFile")?;
        Ok(picked.map(|(document, _)| document))
    }

    pub fn choose_folder(&self) -> Result<Option<Document>> {
        let picked = self.pick("pickFolder")?;
        Ok(picked.map(|(document, _)| document))
    }

    pub fn choose_place(&self) -> Result<Option<Place>> {
        Ok(self.pick("pickFolder")?.map(|(folder, name)| Place {
            phone: folder.phone,
            address: folder.address,
            name: name.unwrap_or(folder.name),
        }))
    }

    /// Asks the person. A folder comes with the words that say where it is.
    fn pick(&self, command: &str) -> Result<Option<(Document, Option<String>)>> {
        #[derive(Deserialize)]
        struct Picked {
            address: Option<String>,
            name: Option<String>,
            place: Option<String>,
        }
        let picked: Picked = self
            .0
            .ask(command, json!({}))
            .map_err(Error::at(Path::new("The chosen item")))?;
        let (Some(address), Some(name)) = (picked.address, picked.name) else {
            return Ok(None);
        };
        let document = Document {
            phone: self.0.clone(),
            address,
            name,
            is_folder: picked.place.is_some(),
        };
        Ok(Some((document, picked.place)))
    }
}

#[derive(Clone)]
pub struct Document {
    phone: Phone,
    address: String,
    name: String,
    is_folder: bool,
}

impl Document {
    pub fn name(&self) -> String {
        self.name.clone()
    }

    pub fn is_folder(&self) -> bool {
        self.is_folder
    }

    /// Android does not say in which folder a file is, or allow to write there.
    pub fn place(&self) -> Option<Place> {
        None
    }

    pub fn measure(&self) -> Result<Size> {
        if self.is_folder {
            return Ok(measure(&Folder::new(self))?);
        }
        let metadata = self.open()?.metadata().map_err(self.failed())?;
        Ok(Size {
            files: 1,
            bytes: metadata.len(),
        })
    }

    pub fn open(&self) -> Result<File> {
        let file = self.phone.open(&self.address, false);
        Ok(file.map_err(self.failed())?)
    }

    pub fn show(&self) -> Result<()> {
        let input = json!({ "address": self.address });
        let shown: io::Result<Value> = self.phone.ask("share", input);
        shown.map(|_| ()).map_err(|_| Failure {
            code: "DEVICE",
            message: "Android could not share it. Open your files and share it from there."
                .to_owned(),
        })
    }

    fn failed(&self) -> impl FnOnce(io::Error) -> Error {
        Error::at(Path::new(&self.name))
    }
}

/// A folder to protect. Remembers the address of everything that was listed.
struct Folder<'a> {
    phone: &'a Phone,
    addresses: Mutex<HashMap<PathBuf, String>>,
}

impl<'a> Folder<'a> {
    fn new(document: &'a Document) -> Self {
        let root = (PathBuf::new(), document.address.clone());
        Self {
            phone: &document.phone,
            addresses: Mutex::new(HashMap::from([root])),
        }
    }

    fn address(&self, name: &Path) -> Result<String, Error> {
        let addresses = self
            .addresses
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        addresses
            .get(name)
            .cloned()
            .ok_or_else(|| Error::at(name)(io::ErrorKind::NotFound.into()))
    }
}

impl Source for Folder<'_> {
    fn list(&self, folder: &Path) -> Result<Vec<Item>, Error> {
        let listed = self.phone.list(&self.address(folder)?);
        let listed = listed.map_err(Error::at(folder))?;
        let mut addresses = self
            .addresses
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        Ok(listed
            .into_iter()
            .map(|item| {
                addresses.insert(folder.join(&item.name), item.address);
                let kind = if item.is_folder {
                    Kind::Folder {
                        modified: (item.modified > 0)
                            .then(|| UNIX_EPOCH + Duration::from_millis(item.modified)),
                    }
                } else if item.is_file {
                    Kind::File { size: item.size }
                } else {
                    Kind::Other
                };
                Item {
                    name: item.name.into(),
                    kind,
                }
            })
            .collect())
    }

    fn open(&self, file: &Path) -> Result<File, Error> {
        let address = self.address(file)?;
        self.phone.open(&address, false).map_err(Error::at(file))
    }
}

/// A folder that results go into.
#[derive(Clone)]
pub struct Place {
    phone: Phone,
    address: String,
    name: String,
}

impl Place {
    pub fn name(&self) -> String {
        self.name.clone()
    }

    pub fn lock(&self, document: &Document, name: &str, protection: &Protection) -> Result<Made> {
        if document.is_folder && self.is_inside(document) {
            return Err(Error::InsideSource(name.into()).into());
        }
        let mut result = Unfinished::new(self);
        let mut output = result.start_file()?;
        let mut skipped = Vec::new();
        if document.is_folder {
            let report = protect_folder(&Folder::new(document), &mut output, protection)?;
            skipped.extend(report.skipped.iter().map(|path| path.display().to_string()));
        } else {
            let mut writer = protected_writer(&mut output, protection)?;
            io::copy(&mut document.open()?, &mut writer).map_err(document.failed())?;
            writer.finish()?;
        }
        output.sync_all().map_err(Error::at(Path::new(name)))?;
        Ok(Made {
            document: result.finish(name)?,
            skipped,
        })
    }

    pub fn unlock(&self, document: &Document, name: &str, secret: &Secret) -> Result<Made> {
        let mut result = Unfinished::new(self);
        let opened = open_into(document.open()?, &mut result, secret)?;
        let mut document = result.finish(name)?;
        document.is_folder = opened == Opened::Folder;
        Ok(Made {
            document,
            skipped: Vec::new(),
        })
    }

    pub fn write(&self, name: &str, text: &str) -> Result<Made> {
        let mut result = Unfinished::new(self);
        let mut output = result.start_file()?;
        output
            .write_all(text.as_bytes())
            .and_then(|()| output.sync_all())
            .map_err(Error::at(Path::new(name)))?;
        Ok(Made {
            document: result.finish(name)?,
            skipped: Vec::new(),
        })
    }

    /// Addresses in the phone's storage end with the path of the document, where `%2F` is a slash.
    fn is_inside(&self, folder: &Document) -> bool {
        let path = |address: &str| address.rsplit("/document/").next().map(str::to_owned);
        let (Some(place), Some(folder)) = (path(&self.address), path(&folder.address)) else {
            return false;
        };
        place.strip_prefix(&folder).is_some_and(|rest| {
            rest.is_empty() || rest.starts_with("%2F") || folder.ends_with("%3A")
        })
    }
}

/// Collects under a hidden name, and is deleted unless it is finished.
struct Unfinished<'a> {
    place: &'a Place,
    /// The one file or folder. Its parts have the names inside of it, and it has the empty one.
    addresses: HashMap<PathBuf, String>,
}

impl<'a> Unfinished<'a> {
    fn new(place: &'a Place) -> Self {
        Self {
            place,
            addresses: HashMap::new(),
        }
    }

    fn start(&mut self, is_folder: bool) -> Result<String, Error> {
        let Place { phone, address, .. } = self.place;
        let made = phone
            .create(address, UNFINISHED, is_folder)
            .map_err(Error::at(Path::new(&self.place.name)))?;
        self.addresses.insert(PathBuf::new(), made.clone());
        Ok(made)
    }

    fn add(&mut self, name: &Path, is_folder: bool) -> Result<String, Error> {
        let parent = name.parent().unwrap_or(Path::new(""));
        self.add_folder(parent)?;
        let label = name.file_name().and_then(OsStr::to_str);
        let made = match (self.addresses.get(parent), label) {
            (Some(parent), Some(label)) => self.place.phone.create(parent, label, is_folder),
            _ => Err(io::ErrorKind::InvalidFilename.into()),
        };
        made.map_err(Error::at(name))
    }

    fn finish(mut self, name: &str) -> Result<Document> {
        let phone = &self.place.phone;
        let address = self.addresses.get(Path::new("")).cloned();
        let named: Named = phone
            .ask("rename", json!({ "address": address, "name": name }))
            .map_err(Error::at(Path::new(name)))?;
        self.addresses.clear();
        Ok(Document {
            phone: phone.clone(),
            address: named.address,
            name: named.name,
            is_folder: false,
        })
    }
}

impl Drop for Unfinished<'_> {
    fn drop(&mut self) {
        if let Some(address) = self.addresses.get(Path::new("")) {
            // Nothing more can be done about it here, and the first failure is the one to show.
            let _: io::Result<Value> = self
                .place
                .phone
                .ask("delete", json!({ "address": address }));
        }
    }
}

impl Target for Unfinished<'_> {
    fn start_file(&mut self) -> Result<File, Error> {
        let address = self.start(false)?;
        let file = self.place.phone.open(&address, true);
        file.map_err(Error::at(Path::new(&self.place.name)))
    }

    fn start_folder(&mut self) -> Result<(), Error> {
        self.start(true).map(|_| ())
    }

    fn add_folder(&mut self, name: &Path) -> Result<(), Error> {
        if !self.addresses.contains_key(name) {
            let address = self.add(name, true)?;
            self.addresses.insert(name.to_owned(), address);
        }
        Ok(())
    }

    fn add_file(&mut self, name: &Path) -> Result<File, Error> {
        let address = self.add(name, false)?;
        let file = self.place.phone.open(&address, true);
        file.map_err(Error::at(name))
    }

    fn finish_file(&mut self, file: File, name: &Path, details: Details) -> Result<(), Error> {
        // Android does not let every app set the time, which is worth less than the file.
        let _ = file.set_modified(details.modified);
        file.sync_all().map_err(Error::at(name))
    }
}
