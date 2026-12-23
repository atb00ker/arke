use serde::Serialize;

pub type Result<T, E = Failure> = std::result::Result<T, E>;

/// What the page shows, with the stable code of the library.
#[derive(Clone, Debug, Serialize)]
pub struct Failure {
    pub code: &'static str,
    pub message: String,
}

impl From<arke_files::Error> for Failure {
    fn from(error: arke_files::Error) -> Self {
        Self {
            code: error.code(),
            message: error.to_string(),
        }
    }
}

impl From<arke::Error> for Failure {
    fn from(error: arke::Error) -> Self {
        arke_files::Error::from(error).into()
    }
}

/// The page asks about something that it did not get from here, or the system failed.
impl From<tauri::Error> for Failure {
    fn from(error: tauri::Error) -> Self {
        Self {
            code: "DEVICE",
            message: format!("This device did not do it: {error}"),
        }
    }
}
