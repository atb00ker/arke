use axum::Json;
use serde::Serialize;

use crate::messages::DetailsResponse;

pub(crate) const STATEMENT: &str = "This service works on a server, not on your device. What you \
send, including passwords and keys, leaves your device, and whoever runs the server could read it \
while it is processed. The service does not store or log it. To keep everything on your device, \
use an Arke app, the command line tool or the library instead.";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Privacy {
    processed_on: &'static str,
    content_leaves_device: bool,
    content_stored: bool,
    content_logged: bool,
    statement: &'static str,
}

pub(crate) async fn show() -> Json<DetailsResponse<Privacy>> {
    Json(DetailsResponse {
        data: Privacy {
            processed_on: "server",
            content_leaves_device: true,
            content_stored: false,
            content_logged: false,
            statement: STATEMENT,
        },
    })
}
