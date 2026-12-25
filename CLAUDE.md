# CLAUDE.md

Before starting a substantial task, check the current [DotMCP development working agreement](https://github.com/atb00ker/dotmcp/blob/main/development/CLAUDE.md) and its linked rules and skills on the default branch. Follow the guidance relevant to the task alongside the user’s latest instructions and this repository’s instructions. If DotMCP is unavailable, use the owner’s reviewed brief and local guidance, and report the access limitation.

Arke lets people protect and sign messages, files and folders without knowing cryptography. [README.md](README.md) maps the repository, [ADR 001](docs/adr/001-layout.md) explains the layout and where it leaves the shared template, and [the coverage table](docs/product/coverage.md) shows what is left.

## Rules

- Cryptography lives in `packages/core` and nowhere else, and comes from the `age` and `minisign` crates. Never write a primitive, a format or a protocol here. [ADR 002](docs/adr/002-formats-and-defaults.md) has the choices: a change to one updates it in the same pull request.
- Everything except `apps/api` works on the device: no network library, no analytics, no update checks. `node scripts/boundaries.mjs` checks this. No app may use `apps/api`.
- People never see the name of an algorithm. Use the words of [How Arke protects](docs/how-it-works.md): protect, open, sign, check, password, key file, lock. The screens say lock and unlock for protect and open.
- An error says what happened and what to do, and has a stable code. A wrong secret, damage and content that is not protected are different errors.
- Never change or delete the original, never overwrite, and leave nothing behind after a failure. Content of a protected folder may come from a stranger.
- `apps/web` calls the library only through `src/engine`, in a worker, and stores the public halves of keys and nothing secret ([ADR 004](docs/adr/004-web-app.md)). Signing is amber and protecting is mint, everywhere.
- Never log or print passwords, keys or content, and never put them in an error or in `Debug` output. The service logs the route, never the address as sent.
- The apps show the pages of `apps/web`. A page asks `packages/native` through `src/device` and gets a number for a file or folder, never its path. The Android app has no permission, not even for the internet ([ADR 005](docs/adr/005-apps.md)).
- Rust uses `crate::` paths (no `super::` outside test modules).
- No backward compatibility before `1.0.0`: delete old code instead of supporting it. Files that people made must still open.
- Dependency updates do not wait before `1.0.0`. The change that sets that version turns the wait back on, as the [DotMCP dependency updates skill](https://github.com/atb00ker/dotmcp/blob/main/development/skills/dependency-updates/SKILL.md) describes.

## Checks

`make check` before every push (`make tools` once). It tries the web app in Google Chrome; `CHROME_PATH` names another Chromium. For Markdown run `npx markdownlint-cli@0.48.0 "**/*.md" --ignore-path .gitignore`. After a change to `packages/native`, `apps/dap` or `apps/apk` run `make native-check` and `make desktop-test` (WebKitGTK, [packages/native](packages/native/README.md)). After a dependency change run `make audit`, and `make image-test` after a change to the image. The fixtures in `packages/core/fixtures` come from the reference tools: never replace them with files that Arke made.
