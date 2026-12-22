//! An optional web service around `arke`, for programs that cannot run the library themselves.
//!
//! Content leaves the caller's device to get here, so this service cannot make the promise of the
//! apps. It says so in `GET /v1/privacy`, and refuses content from callers that do not state that
//! they know. No app of Arke depends on it. See `docs/service.md`.

mod error;
mod messages;
mod middleware;
mod privacy;
pub mod serve;

use std::sync::Arc;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::middleware::from_fn;
use axum::routing::{get, post};
use tokio::sync::Semaphore;

use crate::error::HttpError;

/// The largest request, content and keys together.
const BODY_LIMIT: usize = 1024 * 1024;

/// Requests that work at the same time. Each needs up to 256 MiB of memory.
const WORKERS: usize = 2;

#[derive(Clone)]
pub(crate) struct AppState {
    workers: Arc<Semaphore>,
}

pub fn create_app() -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/v1/privacy", get(privacy::show))
        .route("/v1/messages/protect", post(messages::protect))
        .route("/v1/messages/open", post(messages::open))
        .route("/v1/messages/sign", post(messages::sign))
        .route("/v1/messages/check", post(messages::check))
        .fallback(|| async { HttpError::NotFound })
        .method_not_allowed_fallback(|| async { HttpError::MethodNotAllowed })
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .layer(from_fn(middleware::deadline))
        .layer(middleware::catch_panics())
        .layer(from_fn(middleware::headers))
        .layer(from_fn(middleware::log))
        .with_state(AppState {
            workers: Arc::new(Semaphore::new(WORKERS)),
        })
}
