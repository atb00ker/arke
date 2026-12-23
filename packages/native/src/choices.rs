use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::Serialize;

use crate::commands::{Done, Made};
use crate::failure::{Failure, Result};
use crate::storage::{Document, Place};

/// What the person chose since the app started. The page can use these and nothing else.
#[derive(Default)]
pub struct Choices {
    documents: Mutex<Vec<Document>>,
    places: Mutex<Vec<Place>>,
}

/// A file or folder, as the page sees it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChosenDocument {
    id: usize,
    name: String,
    is_folder: bool,
    files: u64,
    size: u64,
    /// Where the result goes unless the person chooses another place.
    place: Option<ChosenPlace>,
}

#[derive(Serialize)]
pub struct ChosenPlace {
    id: usize,
    name: String,
}

impl Choices {
    pub fn add_document(&self, document: Document) -> Result<ChosenDocument> {
        let size = document.measure()?;
        let place = match document.place() {
            Some(place) => Some(self.add_place(place)),
            None => self.last_place(),
        };
        let mut documents = lock(&self.documents);
        documents.push(document.clone());
        Ok(ChosenDocument {
            id: documents.len() - 1,
            name: document.name(),
            is_folder: document.is_folder(),
            files: size.files,
            size: size.bytes,
            place,
        })
    }

    pub fn add_place(&self, place: Place) -> ChosenPlace {
        let mut places = lock(&self.places);
        let name = place.name();
        places.push(place);
        ChosenPlace {
            id: places.len() - 1,
            name,
        }
    }

    /// Remembers what Arke made, so that the page can ask to show it.
    pub fn finish(&self, made: Made, place: &Place) -> Done {
        let mut documents = lock(&self.documents);
        documents.push(made.document.clone());
        Done {
            made: documents.len() - 1,
            name: made.document.name(),
            place: place.name(),
            is_folder: made.document.is_folder(),
            skipped: made.skipped,
        }
    }

    pub fn document(&self, id: usize) -> Result<Document> {
        lock(&self.documents).get(id).cloned().ok_or_else(unknown)
    }

    pub fn place(&self, id: usize) -> Result<Place> {
        lock(&self.places).get(id).cloned().ok_or_else(unknown)
    }

    fn last_place(&self) -> Option<ChosenPlace> {
        let places = lock(&self.places);
        places.last().map(|place| ChosenPlace {
            id: places.len() - 1,
            name: place.name(),
        })
    }
}

fn lock<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

fn unknown() -> Failure {
    Failure {
        code: "NOT_CHOSEN",
        message: "Choose it again. Arke no longer knows this file or folder.".to_owned(),
    }
}
