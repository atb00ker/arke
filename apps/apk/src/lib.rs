//! Arke for Android (`apps/apk/README.md`): the web app, with what `packages/native` and the Kotlin
//! in `gen/android` add to it.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .plugin(arke_native::device())
        .run(tauri::generate_context!())
        .expect("Arke could not start");
}
