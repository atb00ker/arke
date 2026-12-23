use std::io::BufReader;

use arke::{Effort, KeyFile, Lock, Needed, Password, Protection, Secret, SigningKey};
use serde::{Deserialize, Serialize};
use tauri::async_runtime::spawn_blocking;
use tauri::{AppHandle, Manager, State};

use crate::choices::{Choices, ChosenDocument, ChosenPlace};
use crate::failure::Result;
use crate::storage::{Document, Place, Storage};
use crate::work::Work;

const PROTECTED: &str = ".age";
const SIGNATURE: &str = ".minisig";

/// How to lock something. Has no `Debug`, because of the password.
#[derive(Deserialize)]
#[serde(untagged)]
pub enum LockWith {
    Password {
        password: String,
        effort: EffortChoice,
    },
    Locks {
        locks: Vec<String>,
    },
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EffortChoice {
    Faster,
    Balanced,
    Stronger,
}

/// What unlocks something. Has no `Debug`, because it is secret.
#[derive(Deserialize)]
#[serde(untagged, rename_all_fields = "camelCase")]
pub enum UnlockWith {
    Password { password: String },
    KeyFile { key_file: KeyText },
}

/// The text of a key file and the password it was saved with.
#[derive(Deserialize)]
pub struct KeyText {
    text: String,
    password: Option<String>,
}

/// What Arke made. `made` is its number for [`show`], and `place` is where it is.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Done {
    pub made: usize,
    pub name: String,
    pub place: String,
    pub is_folder: bool,
    /// Links and special files, which are not in the result.
    pub skipped: Vec<String>,
}

/// A new file or folder and what was left out of it.
pub struct Made {
    pub document: Document,
    pub skipped: Vec<String>,
}

#[tauri::command]
pub async fn choose_file(app: AppHandle) -> Result<Option<ChosenDocument>> {
    choose(app, Storage::choose_file).await
}

#[tauri::command]
pub async fn choose_folder(app: AppHandle) -> Result<Option<ChosenDocument>> {
    choose(app, Storage::choose_folder).await
}

async fn choose(
    app: AppHandle,
    ask: fn(&Storage) -> Result<Option<Document>>,
) -> Result<Option<ChosenDocument>> {
    away(move || match ask(&app.state::<Storage>())? {
        Some(document) => app.state::<Choices>().add_document(document).map(Some),
        None => Ok(None),
    })
    .await
}

#[tauri::command]
pub async fn choose_place(app: AppHandle) -> Result<Option<ChosenPlace>> {
    away(move || {
        let place = app.state::<Storage>().choose_place()?;
        Ok(place.map(|place| app.state::<Choices>().add_place(place)))
    })
    .await
}

#[tauri::command]
pub async fn needs_key_file(choices: State<'_, Choices>, document: usize) -> Result<bool> {
    let document = choices.document(document)?;
    away(move || Ok(arke::needed(document.open()?)? == Needed::KeyFile)).await
}

#[tauri::command]
pub async fn lock(
    app: AppHandle,
    document: usize,
    place: usize,
    protection: LockWith,
) -> Result<Done> {
    make(app, document, place, move |document, place| {
        let protection = protection.read()?;
        place.lock(
            document,
            &format!("{}{PROTECTED}", document.name()),
            &protection,
        )
    })
    .await
}

#[tauri::command]
pub async fn unlock(
    app: AppHandle,
    document: usize,
    place: usize,
    secret: UnlockWith,
) -> Result<Done> {
    make(app, document, place, move |document, place| {
        let secret = secret.read()?;
        place.unlock(document, &opened_name(&document.name()), &secret)
    })
    .await
}

/// Writes the signature of a file into a file of its own.
#[tauri::command]
pub async fn sign(
    app: AppHandle,
    document: usize,
    place: usize,
    key: KeyText,
    note: String,
) -> Result<Done> {
    make(app, document, place, move |document, place| {
        let key = SigningKey::parse(&key.text, key.password().as_ref())?;
        let signature = arke::sign(BufReader::new(document.open()?), &key, &note)?;
        place.write(&format!("{}{SIGNATURE}", document.name()), &signature)
    })
    .await
}

/// Gives the signer's note when the signature is right, and fails when it is not.
#[tauri::command]
pub async fn check(
    choices: State<'_, Choices>,
    document: usize,
    signature: String,
    signer: String,
) -> Result<String> {
    let document = choices.document(document)?;
    away(move || {
        let content = BufReader::new(document.open()?);
        Ok(arke::check(content, &signature, &signer.parse()?)?)
    })
    .await
}

/// Asks where to save a text, such as a new key file. Nothing when the person changed their mind.
#[tauri::command]
pub async fn save_text(app: AppHandle, name: String, text: String) -> Result<Option<Done>> {
    away(move || {
        let Some(place) = app.state::<Storage>().choose_place()? else {
            return Ok(None);
        };
        let made = place.write(&name, &text)?;
        Ok(Some(app.state::<Choices>().finish(made, &place)))
    })
    .await
}

/// Shows something Arke made in the file manager.
#[tauri::command]
pub async fn show(choices: State<'_, Choices>, made: usize) -> Result<()> {
    let document = choices.document(made)?;
    away(move || document.show()).await
}

async fn make(
    app: AppHandle,
    document: usize,
    place: usize,
    work: impl FnOnce(&Document, &Place) -> Result<Made> + Send + 'static,
) -> Result<Done> {
    away(move || {
        let _working = app.state::<Work>().start();
        let choices = app.state::<Choices>();
        let (document, place) = (choices.document(document)?, choices.place(place)?);
        let made = work(&document, &place)?;
        Ok(choices.finish(made, &place))
    })
    .await
}

/// Files and passwords take time, and the window has to go on.
async fn away<T: Send + 'static>(
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    spawn_blocking(work).await?
}

impl LockWith {
    fn read(self) -> arke::Result<Protection> {
        match self {
            Self::Password { password, effort } => Ok(Protection::Password {
                password: Password::new(&password),
                effort: match effort {
                    EffortChoice::Faster => Effort::Faster,
                    EffortChoice::Balanced => Effort::Balanced,
                    EffortChoice::Stronger => Effort::Stronger,
                },
            }),
            Self::Locks { locks } => locks
                .iter()
                .map(|lock| lock.parse())
                .collect::<arke::Result<Vec<Lock>>>()
                .map(Protection::Locks),
        }
    }
}

impl UnlockWith {
    fn read(self) -> arke::Result<Secret> {
        match self {
            Self::Password { password } => Ok(Password::new(&password).into()),
            Self::KeyFile { key_file } => {
                KeyFile::parse(&key_file.text, key_file.password().as_ref()).map(Secret::from)
            }
        }
    }
}

impl KeyText {
    fn password(&self) -> Option<Password> {
        self.password.as_deref().map(Password::new)
    }
}

fn opened_name(protected: &str) -> String {
    match protected.strip_suffix(PROTECTED) {
        Some(name) if !name.is_empty() => name.to_owned(),
        _ => format!("opened-{protected}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_opened_file_gets_its_name_back() {
        assert_eq!(opened_name("trip.age"), "trip");
        assert_eq!(opened_name("photo.jpg.age"), "photo.jpg");
        assert_eq!(opened_name(".age"), "opened-.age");
        assert_eq!(opened_name("download"), "opened-download");
    }
}
