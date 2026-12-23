//! What the desktop and Android apps give the web app that a browser does not have: files of any
//! size and whole folders. `apps/web/src/device` is the other side.
//!
//! The page never sees or names a path. A person chooses files and folders in a dialog of the
//! system, and the page gets a number for each choice.

mod choices;
mod commands;
mod failure;
mod work;

#[cfg(not(target_os = "android"))]
mod computer;
#[cfg(not(target_os = "android"))]
use computer as storage;
#[cfg(target_os = "android")]
mod phone;
#[cfg(target_os = "android")]
use phone as storage;

use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Url, Wry};
use tauri_plugin_opener::OpenerExt;

use crate::choices::Choices;
use crate::storage::Storage;
use crate::work::Work;

#[cfg(not(target_os = "android"))]
pub use crate::work::finish_first;

/// The only address outside of the app that a link on the page leads to.
const SOURCE_CODE: &str = "https://github.com/atb00ker/arke";

/// The commands of the page. `build.rs` of each app lists the same names.
pub fn device() -> TauriPlugin<Wry> {
    Builder::new("device")
        .invoke_handler(tauri::generate_handler![
            commands::choose_file,
            commands::choose_folder,
            commands::choose_place,
            commands::needs_key_file,
            commands::lock,
            commands::unlock,
            commands::sign,
            commands::check,
            commands::save_text,
            commands::show,
        ])
        .setup(|app, api| {
            app.manage(Storage::new(app, api)?);
            app.manage(Choices::default());
            app.manage(Work::default());
            Ok(())
        })
        .on_navigation(|webview, url| {
            let page = webview.config().build.dev_url.as_ref();
            if is_page(url, page.filter(|_| tauri::is_dev())) {
                return true;
            }
            if url.as_str() == SOURCE_CODE {
                // Without a browser the link does nothing.
                let _ = webview.opener().open_url(SOURCE_CODE, None::<&str>);
            }
            false
        })
        .build()
}

/// Whether an address belongs to the app. It has another form on Linux than on Android.
fn is_page(url: &Url, development: Option<&Url>) -> bool {
    let host = url.host_str();
    let is_bundled = match url.scheme() {
        "tauri" => host == Some("localhost"),
        "http" => host == Some("tauri.localhost"),
        _ => false,
    };
    (is_bundled && url.port().is_none())
        || development.is_some_and(|page| page.origin() == url.origin())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_shows_the_app_only() {
        let is_page = |text: &str| is_page(&text.parse().expect("an address"), None);
        assert!(is_page("tauri://localhost/unlock/text"));
        assert!(is_page("http://tauri.localhost/"));
        for other in [
            SOURCE_CODE,
            "http://localhost:4000/",
            "http://tauri.localhost:8080/",
            "http://tauri.localhost.example.com/",
            "file:///etc/passwd",
            "data:text/html,hi",
        ] {
            assert!(!is_page(other), "{other}");
        }
    }
}
