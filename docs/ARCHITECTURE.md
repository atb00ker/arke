# Arke Architecture

## Components

- A portable Rust core provides text protection, opening, signatures and key material via established age and minisign formats. Shared limits and stable failure categories keep clients consistent.
- The files layer handles native streams and archives. Keep originals intact, stage output and publish only completed work. Enforce archive paths within a fresh destination.
- Browser bindings expose the same operations through WebAssembly, with the web shell retaining settings, public keys and app assets. Secrets and payloads stay out of persistent browser state. Native shells grant explicit filesystem access and platform sharing.
- The CLI supplies the same local operations with predictable output names and scriptable failures. Its streams and the native file flows avoid loading a folder or large file into browser memory.
- The separate HTTP service only handles bounded JSON message operations. Require per-operation processing consent, isolate it from local applications and avoid storing or logging inputs. Put deployment access controls and TLS in the proxy.

## Trust and Recovery

Separate public locks from private opening keys and public signing identities from signing keys. Preserve explicit public-key confirmation. A spare recipient key can recover material protected for it. Changing a key does not change exposure of previously shared copies. Portable age archives and minisign signatures can be opened or verified by compatible software.

## Verification

Exercise independent sender and recipient sessions, old and new copies, multiple recipients, local offline use, failed folders, signature mismatch, explicit service consent and resource limits. Check native storage permission boundaries separately from browser behavior.

See [Features](FEATURE.md) for precise behavior and [the companion document](IDEA.md) for its context.
