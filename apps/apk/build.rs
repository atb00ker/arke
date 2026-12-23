use tauri_build::{Attributes, DefaultPermissionRule, InlinedPlugin};

fn main() {
    // `paint` is in `DevicePlugin.kt`, the others are in `packages/native`.
    let device = InlinedPlugin::new()
        .commands(&[
            "choose_file",
            "choose_folder",
            "choose_place",
            "needs_key_file",
            "lock",
            "unlock",
            "sign",
            "check",
            "save_text",
            "paint",
        ])
        .default_permission(DefaultPermissionRule::AllowAllCommands);
    tauri_build::try_build(Attributes::new().plugin("device", device))
        .expect("the Tauri build step failed");
}
