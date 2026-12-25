# ADR 001: One Library, Thin Programs Around It

## Status

Accepted

## Context

Arke has to work in a browser, on desktops, on phones, in a terminal, as a library and as an optional web service. All of them must protect in the same way, or a message made in one could not be opened in another. The shared template, [RustInit](https://github.com/atb00ker/template-rust-init), is for applications with accounts, an API server and a database.

## Decision

All rules live in one Rust library, `packages/core`. It reads and writes streams and text, and knows nothing about files, networks or screens. Everything else is a thin layer that calls it.

| Path | What it adds |
| --- | --- |
| `packages/core` (`arke`) | Protect, open, sign, check, passwords, key files |
| `packages/files` (`arke-files`) | Files and folders on this device |
| `packages/wasm` (`arke-wasm`) | The library for web pages, as WebAssembly |
| `apps/cli` (`arke`) | The command line tool |
| `apps/web` | The screens in a browser ([ADR 004](004-web-app.md)) |
| `packages/native` (`arke-native`) | Files and folders for the screens, in the apps ([ADR 005](005-apps.md)) |
| `apps/dca` (`arke-dca`) | The desktop app for Linux |
| `apps/apk` (`arke-apk`) | The Android app |
| `apps/api` (`server`) | The optional web service ([ADR 003](003-optional-service.md)) |

These parts of the template do not apply, because there are no accounts and nothing is stored: RSAuth, `packages/database`, migrations, seeds, and the domain, contract and repository layers. The checks, the workflows, the import rules and the boundary script are the template's.

## Consequences

- `scripts/boundaries.mjs` fails when a crate other than `apps/api` depends on a network library, or when a crate other than `packages/core` uses a cryptography library.
- A screen has no protection logic of its own to get wrong.
- The browser downloads about 1.3 MB for the library once, compressed.
