// Which workspace crates must not depend on which others, checked by `scripts/boundaries.mjs`.
// Cargo already limits a crate to what its Cargo.toml lists. These rules keep the wrong entries
// out of it. Dependencies of tests are not checked.
// `only` lists everything a crate may depend on, so a new dependency fails until it is approved.

const NETWORK = ["axum", "hyper", "hyper-util", "reqwest", "tokio", "tower-http"];
const NATIVE_NETWORK = [
  ...NETWORK,
  "tauri-plugin-http",
  "tauri-plugin-updater",
  "tauri-plugin-upload",
  "tauri-plugin-websocket",
];
const CRYPTOGRAPHY = ["age", "minisign", "sha2", "zxcvbn"];

/** @type {{ forbidden: { name: string, severity: "error" | "warn", comment: string, from: string, to?: string[], only?: string[] }[] }} */
export default {
  forbidden: [
    {
      name: "core-approved-only",
      severity: "error",
      comment:
        "packages/core may depend on these crates only. Put IO, frameworks and SDKs behind a port in an adapter crate; only the owner approves a new one (DotMCP domain-driven-design skill)",
      from: "arke",
      only: [
        "age",
        "getrandom",
        "minisign",
        "sha2",
        "thiserror",
        "unicode-normalization",
        "zxcvbn",
      ],
    },
    {
      name: "core-is-local",
      severity: "error",
      comment:
        "packages/core runs on every device: no network, no files, no other crate of the workspace",
      from: "arke",
      to: [...NETWORK, "arke-api", "arke-cli", "arke-files", "arke-wasm", "tempfile"],
    },
    {
      name: "files-are-local",
      severity: "error",
      comment: "packages/files works on this device only",
      from: "arke-files",
      to: [...NETWORK, ...CRYPTOGRAPHY, "arke-api", "arke-cli", "arke-wasm"],
    },
    {
      name: "wasm-is-local",
      severity: "error",
      comment: "packages/wasm must not reach the network, and leaves cryptography to packages/core",
      from: "arke-wasm",
      to: [...NETWORK, ...CRYPTOGRAPHY, "arke-api", "arke-cli", "arke-files", "web-sys"],
    },
    {
      name: "cli-is-local",
      severity: "error",
      comment: "apps/cli works on this device only, and never through the service",
      from: "arke-cli",
      to: [...NETWORK, ...CRYPTOGRAPHY, "arke-api"],
    },
    {
      name: "apps-are-local",
      severity: "error",
      comment:
        "The desktop and Android apps work on this device only, and never through the service",
      from: "arke-native",
      to: [...NATIVE_NETWORK, ...CRYPTOGRAPHY, "arke-api", "arke-cli"],
    },
    {
      name: "desktop-app-is-a-window",
      severity: "error",
      comment: "apps/dca only starts the window. Everything else is in packages/native",
      from: "arke-dca",
      to: [...NATIVE_NETWORK, ...CRYPTOGRAPHY, "arke", "arke-api", "arke-files"],
    },
    {
      name: "android-app-is-a-window",
      severity: "error",
      comment: "apps/apk only starts the window. Everything else is in packages/native",
      from: "arke-apk",
      to: [...NATIVE_NETWORK, ...CRYPTOGRAPHY, "arke", "arke-api", "arke-files"],
    },
    {
      name: "api-keeps-nothing",
      severity: "error",
      comment: "apps/api has no storage, and leaves cryptography to packages/core",
      from: "arke-api",
      to: [...CRYPTOGRAPHY, "arke-files", "sqlx", "tempfile"],
    },
  ],
};
