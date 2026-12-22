use arke_api::create_app;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use axum::response::Response;
use serde_json::{Value, json};
use tower::ServiceExt;

const PASSWORD: &str = "ocean-lamp-seven-gravel-tulip";

async fn send(path: &str, body: &Value) -> Response {
    let request = Request::post(path)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .expect("request");
    create_app().oneshot(request).await.expect("response")
}

async fn read(response: Response) -> (StatusCode, Value) {
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    (status, serde_json::from_slice(&bytes).expect("json"))
}

async fn post(path: &str, mut body: Value) -> (StatusCode, Value) {
    body["acceptServerProcessing"] = true.into();
    read(send(path, &body).await).await
}

async fn succeed(path: &str, body: Value) -> Value {
    let (status, mut answer) = post(path, body).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    answer["data"].take()
}

async fn fail(path: &str, body: Value, status: StatusCode, code: &str) {
    let (actual, answer) = post(path, body).await;
    assert_eq!(
        (actual, answer["code"].as_str()),
        (status, Some(code)),
        "{answer}"
    );
}

#[tokio::test]
async fn tells_where_content_goes_before_taking_any() {
    let request = Request::get("/v1/privacy")
        .body(Body::empty())
        .expect("request");
    let response = create_app().oneshot(request).await.expect("response");
    assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    let (status, answer) = read(response).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(answer["data"]["processedOn"], "server");
    assert_eq!(answer["data"]["contentLeavesDevice"], true);

    for path in [
        "/v1/messages/protect",
        "/v1/messages/open",
        "/v1/messages/sign",
        "/v1/messages/check",
    ] {
        let body = json!({
            "text": "hello", "password": PASSWORD, "signingKey": "", "signature": "", "signer": ""
        });
        let (status, answer) = read(send(path, &body).await).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(answer["code"], "SERVER_PROCESSING_NOT_ACCEPTED");
        assert!(
            answer["error"]
                .as_str()
                .expect("text")
                .contains("leaves your device")
        );
    }
}

#[tokio::test]
async fn protects_and_opens_with_a_password() {
    let protected = succeed(
        "/v1/messages/protect",
        json!({ "text": "Meet me at noon", "password": PASSWORD, "effort": "faster" }),
    )
    .await;
    let text = &protected["text"];
    let opened = succeed(
        "/v1/messages/open",
        json!({ "text": text, "password": PASSWORD }),
    )
    .await;
    assert_eq!(opened["text"], "Meet me at noon");

    let wrong = json!({ "text": text, "password": "wrong" });
    let unprocessable = StatusCode::UNPROCESSABLE_ENTITY;
    fail("/v1/messages/open", wrong, unprocessable, "WRONG_PASSWORD").await;
    let weak = json!({ "text": "hello", "password": "password" });
    fail("/v1/messages/protect", weak, unprocessable, "WEAK_PASSWORD").await;
}

#[tokio::test]
async fn protects_and_opens_with_a_key_file() {
    use arke::{ExposeSecret, KeyFile, Password};

    let key_file = KeyFile::generate();
    let saved = key_file
        .export(Some(&Password::new(PASSWORD)))
        .expect("exports");
    let protected = succeed(
        "/v1/messages/protect",
        json!({ "text": "Meet me at noon", "locks": [key_file.lock().to_string()] }),
    )
    .await;
    let opened = succeed(
        "/v1/messages/open",
        json!({
            "text": protected["text"],
            "keyFile": saved.expose_secret(),
            "keyPassword": PASSWORD
        }),
    )
    .await;
    assert_eq!(opened["text"], "Meet me at noon");
}

#[tokio::test]
async fn signs_and_checks() {
    use arke::{ExposeSecret, SigningKey};

    let key = SigningKey::generate();
    let signer = key.verifying_key().expect("public key").to_string();
    let signed = succeed(
        "/v1/messages/sign",
        json!({
            "text": "I agree",
            "signingKey": key.export(None).expect("exports").expose_secret(),
            "note": "2026-12-22"
        }),
    )
    .await;
    let mut request = json!({
        "text": "I agree", "signature": signed["signature"], "signer": signer
    });
    let checked = succeed("/v1/messages/check", request.clone()).await;
    assert_eq!(checked["note"], "2026-12-22");
    request["text"] = "I disagree".into();
    let status = StatusCode::UNPROCESSABLE_ENTITY;
    fail("/v1/messages/check", request, status, "CHANGED").await;
}

#[tokio::test]
async fn refuses_requests_that_ask_for_too_much_memory() {
    use arke::{Effort, Password, Protection, protect_text};

    let protection = Protection::Password {
        password: Password::new(PASSWORD),
        effort: Effort::Stronger,
    };
    let text = protect_text("hello", &protection).expect("protects");
    let body = json!({ "text": text, "password": PASSWORD });
    let status = StatusCode::UNPROCESSABLE_ENTITY;
    fail("/v1/messages/open", body, status, "TOO_DEMANDING").await;

    let large = json!({ "text": "a".repeat(1024 * 1024), "password": PASSWORD });
    let status = StatusCode::PAYLOAD_TOO_LARGE;
    fail("/v1/messages/protect", large, status, "PAYLOAD_TOO_LARGE").await;
}

#[tokio::test]
async fn refuses_unclear_requests() {
    let status = StatusCode::BAD_REQUEST;
    for (path, body) in [
        (
            "/v1/messages/protect",
            json!({ "text": "a", "password": PASSWORD, "locks": ["age1"] }),
        ),
        ("/v1/messages/open", json!({ "text": "a" })),
        ("/v1/messages/open", json!({ "password": PASSWORD })),
        (
            "/v1/messages/protect",
            json!({ "text": "a", "password": PASSWORD, "effort": "stronger" }),
        ),
    ] {
        fail(path, body, status, "VALIDATION_ERROR").await;
    }
    let (status, answer) = post("/v1/nothing", json!({})).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(answer["code"], "NOT_FOUND");
}
