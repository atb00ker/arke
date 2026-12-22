//! Alone in its file, because other tests in the same process would switch its log off.

use std::io;
use std::sync::{Arc, Mutex};

use arke_api::create_app;
use axum::body::{Body, to_bytes};
use axum::http::{Request, header};
use serde_json::json;
use tower::ServiceExt;
use tracing_subscriber::fmt::MakeWriter;

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl io::Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().expect("lock").extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for Log {
    type Writer = Self;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

/// The promise of `GET /v1/privacy`, at the most talkative log level.
#[tokio::test]
async fn logs_no_content() {
    let log = Log::default();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(log.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let marker = "canary-in-the-content";
    for path in [
        "/v1/messages/protect",
        "/v1/messages/open",
        "/v1/messages/sign",
        "/v1/messages/check",
        "/v1/canary-in-the-content?canary-in-the-content",
    ] {
        for body in [
            json!({
                "text": marker, "password": marker, "keyPassword": marker, "signingKey": marker,
                "signature": marker, "signer": marker, "note": marker
            }),
            json!({ "text": marker, "locks": marker, "keyFile": marker }),
        ] {
            let mut body = body;
            body["acceptServerProcessing"] = true.into();
            let request = Request::post(path)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string()))
                .expect("request");
            let response = create_app().oneshot(request).await.expect("response");
            let answer = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body");
            let answer = String::from_utf8(answer.to_vec()).expect("text");
            assert!(!answer.contains(marker), "{answer}");
        }
    }
    let written = String::from_utf8(log.0.lock().expect("lock").clone()).expect("text");
    assert!(written.contains("api.request.answered"));
    assert!(written.contains("/v1/messages/protect"));
    assert!(!written.contains(marker), "{written}");
}
