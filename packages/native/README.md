# Arke Native

What the desktop and Android apps give the web app that a browser does not have: files of any size and whole folders. Each app is a Tauri 2 shell around the same page, and the page asks through the plugin `device` ([`src/device`](../../apps/web/src/device/index.ts)). The decisions are in [ADR 005](../../docs/adr/005-apps.md).

| Command | Answer |
| --- | --- |
| `choose_file`, `choose_folder`, `choose_place` | A number for what the person chose in the dialog of the system, with its name and size |
| `needs_key_file` | Whether a locked file needs a key file or a password |
| `lock`, `unlock`, `sign` | The name of the new file or folder, and where it is |
| `check` | The signer's note, when the signature is right |
| `save_text` | Asks for a folder and saves a text there, such as a new key file |
| `show` | Shows a result in the file manager. The Android app offers to share it |
| `paint` | Gives the bars of the phone the color of the page, only on Android |

`computer.rs` works with paths, `phone.rs` with the documents of Android. Text, keys and passwords stay with the library in the page, like in a browser.

`Cargo.toml` is also the root of the apps' own Cargo workspace, because they need WebKitGTK or the Android NDK and nothing else here does. `make native-check` formats, lints and tests it. On Debian and Ubuntu it needs `libwebkit2gtk-4.1-dev`.
