# Arke

Safe cryptography for people who do not want to learn cryptography. Protect a message, a file or a folder with a password or a key file, and sign things so that others know they are from you. Everything happens on your device, without an account.

The library, the command line tool, the browser package and an optional web service are here. The web, desktop and Android apps come next ([issues](https://github.com/atb00ker/arke/issues)).

[How Arke protects](docs/how-it-works.md) explains it without jargon, also what happens when a password or key file is lost. **Then the content is lost too, so keep a copy.**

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
| [`apps/cli`](apps/cli) | The command line tool |
| [`apps/api`](docs/service.md) | The optional web service. Content sent to it leaves the device |

## Development

`make help` lists the commands, `make tools` installs what the browser package needs, and `make check` runs before every push. The decisions are in [docs/adr](docs/adr), and [the coverage table](docs/product/coverage.md) shows what is done.

No outside expert has reviewed Arke. The cryptography comes from established libraries, and the choices around it are written down in [ADR 002](docs/adr/002-formats-and-defaults.md).

[MIT](LICENSE)
