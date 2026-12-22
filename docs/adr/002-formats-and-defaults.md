# ADR 002: Formats and Safe Defaults

## Status

Accepted. The defaults are the project's own choice and the owner can change them.

## Context

People choose between "a password" and "a key file", never between algorithms. Arke makes the other choices, so they have to be right for people who will not look at them. The requirements ask for vetted cryptography and nothing home-made. [How Arke protects](../how-it-works.md) says the same for people who use it.

## Decision

### Protected Content Is in the age Format

[age](https://age-encryption.org/v1) is a small, published format for files with several independent implementations. Arke uses the Rust crate `age`. Every protected message and file opens with the `age` program, also when Arke no longer exists. Any changed, missing or added byte is noticed.

| Way to protect | What age does |
| --- | --- |
| Password | scrypt makes a key from the password, ChaCha20-Poly1305 encrypts |
| Key file | ML-KEM-768 with X25519 agree on a key, ChaCha20-Poly1305 encrypts |

The key file uses both a new method and a proven one, so content that somebody collects today stays closed when quantum computers arrive, and stays closed if the new method turns out to be weak. The price is a lock of about 2000 characters, which nobody can read out. People compare 30 digits instead: a SHA-256 hash of the lock, cut to about 100 bits.

The older, shorter `age1...` keys are not accepted, because they have no protection against quantum computers.

### Passwords Must Be Strong, and Arke Offers One

Whoever has the protected file can guess passwords without limit, so the password carries everything.

- Arke suggests seven words from the BIP 39 English list (77 bits).
- A chosen password has to withstand an estimated 10^12 guesses, by the `zxcvbn` estimate, which knows common passwords, names, dates and keyboard patterns. A weaker one is refused, not only warned about. The estimate is not a proof: a suggested password is the safer choice.
- Opening never checks strength.
- Letters such as "é", which keyboards write in two ways, are brought to one form (Unicode NFC).

### Faster, Balanced or Stronger

The choice sets the cost of one guess. Measured on one core of a cloud server:

| Choice | scrypt | Memory | Time |
| --- | --- | --- | --- |
| Faster | N = 2^17, r = 8, p = 1 | 128 MiB | 0.3 s |
| Balanced, the default | N = 2^18 | 256 MiB | 0.6 s |
| Stronger | N = 2^20 | 1 GiB | 2.2 s |

"Faster" is the least [OWASP recommends](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html) for scrypt. Each doubling is worth one more bit, and one more word in the password is worth eleven, so the choice matters little next to the password. Content that asks for more than "stronger" is refused, because its maker decides how much memory opening it takes.

### Signatures Are in the minisign Format

[minisign](https://jedisct1.github.io/minisign/) signatures are a few lines of text next to the content, and the `minisign` program checks them too. Arke uses Ed25519 keys. Signing and protecting have separate keys, because they are separate promises.

The format also has signatures that withstand quantum computers (SLH-DSA). They are about 10,000 characters long, and the code is new. Nobody can use a future computer to forge a signature that is checked today, unlike content that is collected today and opened later, so this can wait.

### Keys at Rest

Key files and signing keys are plain text files in the formats of the two tools. Saved with a password, the whole file is protected like any other content, so the `age` program opens that layer. minisign's own password step is not used, because it needs up to 1 GiB of memory, which phones and browsers may not have.

### Recovery

There is no recovery service and no hidden second key. Arke cannot open anything without the password or a key file. What people can do is prepare: write the password down, copy the key file, or protect with the lock of a spare key file as well.

A password cannot be combined with a lock in one file, because the age format forbids it: whoever knows a password should be able to trust that nobody else can open the file or replace its content.

## Consequences

- Everything people make outlives Arke.
- The quantum-safe locks need age 1.3 or newer, or another current implementation.
- Who protected something is not proven. A password proves that the maker knew it. A lock proves nothing, because locks are public. Sign the content where that matters.
- The size of the content stays visible, roughly to the byte, and so does the kind of secret that opens it. Names and the number of files in a folder do not.

## Alternatives Considered

| Alternative | Why Rejected |
| --- | --- |
| A format of our own with Argon2id and XChaCha20-Poly1305 | Nobody else has reviewed it, no other tool opens it, and the password matters far more than scrypt or Argon2id |
| OpenPGP | Decades of options and old algorithms, the opposite of a safe default |
| Password-protected ZIP files | Names stay readable, and programs disagree on the encryption |
| Plain passwords without a strength check | The most likely way for people to lose what they tried to protect |

## When to Look Again

- The `age` crate leaves its experimental state or gets a security audit. Until then an advisory has to be acted on quickly, which the weekly Security workflow helps with.
- SLH-DSA or ML-DSA signatures have been in the common tools for some years.
