//! Arke for Linux (`apps/dap/README.md`): the web app in a window, with what `packages/native`
//! adds to it.

use tauri::Manager;

fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        // Two windows would write to one list of keys.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                // Whether a window may come to the front is up to the desktop.
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .plugin(arke_native::device())
        .on_window_event(arke_native::finish_first)
        .run(tauri::generate_context!())
}
