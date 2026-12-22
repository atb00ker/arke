use axum::Json;
use axum::extract::{FromRequest, Request};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::privacy::STATEMENT;

#[derive(Debug, thiserror::Error)]
pub(crate) enum HttpError {
    #[error(transparent)]
    Arke(#[from] arke::Error),
    #[error("Send \"acceptServerProcessing\": true to show that you know this. {STATEMENT}")]
    NotAccepted,
    #[error("Send either a password or a key, not both and not neither.")]
    OneSecret,
    #[error("The request is not the JSON this address expects. See docs/service.md.")]
    InvalidRequest,
    #[error("The request must be JSON (Content-Type: application/json).")]
    UnsupportedMediaType,
    #[error("The request is larger than 1 MiB. Use an Arke app for larger content.")]
    TooLarge,
    #[error("The request took too long. Try again later.")]
    Timeout,
    #[error("Not found")]
    NotFound,
    #[error("Method not allowed")]
    MethodNotAllowed,
    #[error("An unexpected error occurred")]
    Internal,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
    code: &'static str,
}

impl HttpError {
    fn describe(&self) -> (StatusCode, &'static str) {
        match self {
            Self::Arke(arke::Error::Io(_)) | Self::Internal => {
                (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR")
            }
            Self::Arke(error) => (StatusCode::UNPROCESSABLE_ENTITY, error.code()),
            Self::NotAccepted => (StatusCode::BAD_REQUEST, "SERVER_PROCESSING_NOT_ACCEPTED"),
            Self::OneSecret | Self::InvalidRequest => (StatusCode::BAD_REQUEST, "VALIDATION_ERROR"),
            Self::UnsupportedMediaType => {
                (StatusCode::UNSUPPORTED_MEDIA_TYPE, "UNSUPPORTED_MEDIA_TYPE")
            }
            Self::TooLarge => (StatusCode::PAYLOAD_TOO_LARGE, "PAYLOAD_TOO_LARGE"),
            Self::Timeout => (StatusCode::REQUEST_TIMEOUT, "REQUEST_TIMEOUT"),
            Self::NotFound => (StatusCode::NOT_FOUND, "NOT_FOUND"),
            Self::MethodNotAllowed => (StatusCode::METHOD_NOT_ALLOWED, "METHOD_NOT_ALLOWED"),
        }
    }
}

impl IntoResponse for HttpError {
    fn into_response(self) -> Response {
        let (status, code) = self.describe();
        let error = if status.is_server_error() {
            Self::Internal.to_string()
        } else {
            self.to_string()
        };
        (status, Json(ErrorResponse { error, code })).into_response()
    }
}

/// A JSON request body. Its failures never quote the body, as the messages of the JSON parser do.
pub(crate) struct JsonBody<T>(pub T);

impl<S: Send + Sync, T: DeserializeOwned> FromRequest<S> for JsonBody<T> {
    type Rejection = HttpError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        match Json::<T>::from_request(request, state).await {
            Ok(Json(value)) => Ok(Self(value)),
            Err(rejection) => Err(match rejection.status() {
                StatusCode::PAYLOAD_TOO_LARGE => HttpError::TooLarge,
                StatusCode::UNSUPPORTED_MEDIA_TYPE => HttpError::UnsupportedMediaType,
                _ => HttpError::InvalidRequest,
            }),
        }
    }
}
