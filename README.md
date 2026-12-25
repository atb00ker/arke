<!-- markdownlint-disable MD033 MD041 -->

<div align="center">

<img src="docs/brand/logo/svg/arke-icon.svg" width="88" height="88" alt="" />

# Arke

[![Code quality](https://github.com/atb00ker/arke/actions/workflows/code-quality.yml/badge.svg)](https://github.com/atb00ker/arke/actions/workflows/code-quality.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-157a4e)](LICENSE)

</div>

Safe cryptography for people who do not want to learn cryptography. Protect a message, a file or a folder with a password or a key file, and sign things so that others know they are from you. Everything happens on your device, without an account.

There are apps for Linux and Android, a web app, a command line tool, a library and an optional web service.

[How Arke protects](docs/how-it-works.md) explains it without jargon, also what happens when a password or key file is lost. **Then the content is lost too, so keep a copy.**

## Apps

| App | Get it | Works on |
| --- | --- | --- |
| [Linux](apps/dca/README.md) | `make deb` | Text, files and whole folders |
| [Android](apps/apk/README.md) | `make apk` | Text, files and whole folders |
| [Web](docs/web.md) | `make web` | Text and files up to 512 MiB |

There is no release yet. Every run of the [workflow](https://github.com/atb00ker/arke/actions/workflows/apps.yml) keeps both packages for a week.

## Web App

`make tools` once, then `make web-dev` opens it on <http://localhost:4000>. It locks and unlocks text and files, signs them and checks signatures, without sending anything anywhere. [The web app](docs/web.md) explains how to put it on a web server.

## Command Line

```sh
cargo install --git https://github.com/atb00ker/arke arke-cli

arke protect trip                          # Asks for a password, or makes one, and writes trip.age
arke open trip.age -o trip-again           # Gives the folder back
arke protect - > message.txt               # Protects a message you type
arke open - < message.txt

arke key new my.key                        # Makes a key file, and my.key.pub to share
arke protect photo.jpg --lock sam.key.pub  # Only Sam can open it
arke open photo.jpg.age --key my.key       # Opens what others protected for you

arke signing-key new my.sign
arke sign contract.pdf --key my.sign       # Writes contract.pdf.minisig
arke check contract.pdf --signer sam.sign.pub
```

Arke never changes or deletes the original and never overwrites a file. What it makes also opens with [age](https://age-encryption.org) and [minisign](https://jedisct1.github.io/minisign/).

## Library

```rust
use arke::{Password, Protection, Secret, open_text, protect_text};

let password = Password::generate();
let shared = protect_text("Meet me at noon", &Protection::from(password.clone()))?;
assert_eq!(open_text(&shared, &Secret::from(password))?, "Meet me at noon");
```

| Path | What it is |
| --- | --- |
| [`packages/core`](packages/core/src/lib.rs) | The library `arke`: messages, streams, passwords, key files, signatures |
| [`packages/files`](packages/files/src/lib.rs) | Files and folders on this device |
| [`packages/wasm`](packages/wasm/src/lib.rs) | The library for web pages. `make wasm` builds it into `packages/wasm/pkg` |
| [`packages/native`](packages/native/README.md) | What the apps add to the web app |
| [`apps/web`](docs/web.md) | The web app, which is also the screens of the apps |
| [`apps/dca`](apps/dca/README.md) | The desktop app for Linux |
| [`apps/apk`](apps/apk/README.md) | The Android app |
| [`apps/cli`](apps/cli) | The command line tool |
| [`apps/api`](docs/service.md) | The optional web service. Content sent to it leaves the device |

## Development

`make help` lists the commands, `make tools` installs what the browser package and the web app need, and `make check` runs before every push. The decisions are in [docs/adr](docs/adr), and [the coverage table](docs/product/coverage.md) shows what is done.

No outside expert has reviewed Arke. The cryptography comes from established libraries, and the choices around it are written down in [ADR 002](docs/adr/002-formats-and-defaults.md).

[MIT](LICENSE)

The Arke™ name and logo are trademarks of this project and are not covered by the license. See [TRADEMARKS.md](TRADEMARKS.md) before using them anywhere else.
