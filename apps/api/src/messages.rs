//! The four actions on a message. Requests have no `Debug`, so that no log can show them.

use std::io::Cursor;
use std::sync::Arc;

use arke::{Effort, KeyFile, Lock, Password, Protection, Secret, SigningKey};
use axum::Json;
use axum::extract::State;
use serde::{Deserialize, Deserializer, Serialize};

use crate::AppState;
use crate::error::{HttpError, JsonBody};

/// The most memory one request may use. [`Effort::Stronger`] needs four times as much.
const EFFORT_LIMIT: Effort = Effort::Balanced;

#[derive(Serialize)]
pub(crate) struct DetailsResponse<T> {
    pub data: T,
}

#[derive(Serialize)]
pub(crate) struct Text {
    text: String,
}

#[derive(Serialize)]
pub(crate) struct Signature {
    signature: String,
}

#[derive(Serialize)]
pub(crate) struct Note {
    note: String,
}

type Answer<T> = Result<Json<DetailsResponse<T>>, HttpError>;

/// Every request with content says that its sender knows where the content goes.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Request<T> {
    #[serde(default)]
    accept_server_processing: bool,
    #[serde(flatten)]
    content: T,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
enum EffortChoice {
    Faster,
    #[default]
    Balanced,
}

#[derive(Deserialize)]
pub(crate) struct Protect {
    text: String,
    #[serde(default, deserialize_with = "password")]
    password: Option<Password>,
    #[serde(default)]
    effort: EffortChoice,
    #[serde(default)]
    locks: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Open {
    text: String,
    #[serde(default, deserialize_with = "password")]
    password: Option<Password>,
    key_file: Option<String>,
    #[serde(default, deserialize_with = "password")]
    key_password: Option<Password>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Sign {
    text: String,
    signing_key: String,
    #[serde(default, deserialize_with = "password")]
    key_password: Option<Password>,
    #[serde(default)]
    note: String,
}

#[derive(Deserialize)]
pub(crate) struct Check {
    text: String,
    signature: String,
    signer: String,
}

pub(crate) async fn protect(
    State(state): State<AppState>,
    JsonBody(request): JsonBody<Request<Protect>>,
) -> Answer<Text> {
    let request = accept(request)?;
    let protection = match (request.password, request.locks.as_slice()) {
        (Some(password), []) => Protection::Password {
            password,
            effort: match request.effort {
                EffortChoice::Faster => Effort::Faster,
                EffortChoice::Balanced => Effort::Balanced,
            },
        },
        (None, locks) => {
            let locks: arke::Result<Vec<Lock>> = locks.iter().map(|lock| lock.parse()).collect();
            Protection::Locks(locks?)
        }
        (Some(_), _) => return Err(HttpError::OneSecret),
    };
    work(&state, move || {
        arke::protect_text(&request.text, &protection).map(|text| Text { text })
    })
    .await
}

pub(crate) async fn open(
    State(state): State<AppState>,
    JsonBody(request): JsonBody<Request<Open>>,
) -> Answer<Text> {
    let request = accept(request)?;
    if request.password.is_some() == request.key_file.is_some() {
        return Err(HttpError::OneSecret);
    }
    work(&state, move || {
        let secret = match (request.password, request.key_file) {
            (Some(password), _) => Secret::Password {
                password,
                limit: EFFORT_LIMIT,
            },
            (None, key_file) => {
                KeyFile::parse(&key_file.unwrap_or_default(), request.key_password.as_ref())?.into()
            }
        };
        arke::open_text(&request.text, &secret).map(|text| Text { text })
    })
    .await
}

pub(crate) async fn sign(
    State(state): State<AppState>,
    JsonBody(request): JsonBody<Request<Sign>>,
) -> Answer<Signature> {
    let request = accept(request)?;
    work(&state, move || {
        let key = SigningKey::parse(&request.signing_key, request.key_password.as_ref())?;
        arke::sign(request.text.as_bytes(), &key, &request.note)
            .map(|signature| Signature { signature })
    })
    .await
}

pub(crate) async fn check(
    State(state): State<AppState>,
    JsonBody(request): JsonBody<Request<Check>>,
) -> Answer<Note> {
    let request = accept(request)?;
    work(&state, move || {
        let signer = request.signer.parse()?;
        arke::check(Cursor::new(request.text), &request.signature, &signer)
            .map(|note| Note { note })
    })
    .await
}

fn accept<T>(request: Request<T>) -> Result<T, HttpError> {
    if request.accept_server_processing {
        Ok(request.content)
    } else {
        Err(HttpError::NotAccepted)
    }
}

/// Runs one piece of slow work outside the async threads. It keeps its slot until it is done, also
/// when the caller has left, so the memory in use stays bounded.
async fn work<T: Send + 'static>(
    state: &AppState,
    action: impl FnOnce() -> arke::Result<T> + Send + 'static,
) -> Answer<T> {
    let slot = Arc::clone(&state.workers)
        .acquire_owned()
        .await
        .map_err(|_| HttpError::Internal)?;
    let data = tokio::task::spawn_blocking(move || {
        let _slot = slot;
        action()
    })
    .await
    .map_err(|_| HttpError::Internal)??;
    Ok(Json(DetailsResponse { data }))
}

fn password<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Password>, D::Error> {
    let text = Option::<String>::deserialize(deserializer)?;
    Ok(text.map(|text| Password::new(&text)))
}
